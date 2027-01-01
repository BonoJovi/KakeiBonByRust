use std::path::PathBuf;
use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use zeroize::Zeroizing;
use crate::consts::ADMIN_KEY_LEN;
use crate::user_database::{self, UserDatabaseError};
use crate::legacy_database;
use crate::security::{generate_encryption_salt, hash_password, verify_password, SecurityError};
use crate::consts::{ROLE_ADMIN, ROLE_USER};
use crate::sql_queries;
use crate::services::category;
pub use crate::types::auth::{User, AuthError};

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::DatabaseError(e) => write!(f, "Database error: {}", e),
            AuthError::SecurityError(e) => write!(f, "Security error: {}", e),
            AuthError::InvalidCredentials => write!(f, "Invalid credentials"),
            AuthError::Validation(message) => write!(f, "{}", message),
            AuthError::DuplicateUsername => write!(f, "Username already exists"),
            AuthError::UserDatabase(e) => write!(f, "{}", e),
            AuthError::CommonDatabaseMissing => write!(f, "The common database is missing; restore it from a backup"),
        }
    }
}

impl std::error::Error for AuthError {}

impl From<sqlx::Error> for AuthError {
    fn from(err: sqlx::Error) -> Self {
        AuthError::DatabaseError(err)
    }
}

impl From<UserDatabaseError> for AuthError {
    fn from(err: UserDatabaseError) -> Self {
        AuthError::UserDatabase(err)
    }
}

impl From<SecurityError> for AuthError {
    fn from(err: SecurityError) -> Self {
        AuthError::SecurityError(err)
    }
}

/// Map the domain-specific `AuthError` onto the wire-level `ApiError`
/// so the tauri command wrappers can `?`-propagate it. Same shape as
/// `From<CategoryError>` / `From<UserManagementError>`.
///
/// Codes:
///   - `InvalidCredentials` → `auth_invalid_credentials`
///   - `DatabaseError(e)`   → `database`
///   - `SecurityError(e)`   → `validation` (message preserved for logs)
///   - `UserDatabase(NoAdminKeys)` → `admin_login_required`
impl From<AuthError> for crate::api_error::ApiError {
    fn from(err: AuthError) -> Self {
        use crate::api_error::ApiError;
        match err {
            AuthError::InvalidCredentials => ApiError::auth_invalid_credentials(),
            AuthError::DatabaseError(e) => ApiError::database(e.to_string()),
            AuthError::SecurityError(e) => ApiError::validation(e.to_string()),
            AuthError::Validation(message) => ApiError::validation(message),
            AuthError::DuplicateUsername => ApiError::duplicate_name("User"),
            AuthError::UserDatabase(UserDatabaseError::NoAdminKeys) => ApiError::admin_login_required(),
            AuthError::UserDatabase(e) => ApiError::database(e.to_string()),
            AuthError::CommonDatabaseMissing => ApiError::common_database_missing(),
        }
    }
}

/// Validate a username for registration with the same rule user
/// management applies (latent-audit L25).
fn validate_registration_username(username: &str) -> Result<(), AuthError> {
    crate::validation::validate_username(
        crate::consts::USERNAME_LABEL,
        username,
    )
    .map_err(AuthError::Validation)
}

/// Map an AUTH_INSERT_USER failure: a UNIQUE violation on USERS.NAME is a
/// taken username, not a raw database error (latent-audit L25).
fn map_insert_user_error(err: sqlx::Error) -> AuthError {
    match &err {
        sqlx::Error::Database(db) if db.is_unique_violation() => AuthError::DuplicateUsername,
        _ => AuthError::DatabaseError(err),
    }
}

/// Seed a new user's default categories and NONE account inside the
/// registration transaction (latent-audit L26).
async fn seed_new_user_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
    role_label: &str,
) -> Result<(), AuthError> {
    let seed_error = |what: &str, e: String| {
        AuthError::DatabaseError(sqlx::Error::Configuration(
            format!("Failed to {} for {}: {}", what, role_label, e).into(),
        ))
    };
    category::populate_default_categories_in_tx(tx, user_id)
        .await
        .map_err(|e| seed_error("populate default categories", e.to_string()))?;
    crate::services::account::initialize_none_account_in_tx(tx, user_id)
        .await
        .map_err(|e| seed_error("initialize NONE account", e))?;
    Ok(())
}

pub struct AuthService {
    /// The common database.
    pool: SqlitePool,
    /// Where each user's encrypted database file goes.
    user_db_dir: PathBuf,
    /// The single database of older versions, read until every user's
    /// rows have moved to their own file.
    legacy_db_path: PathBuf,
}

impl AuthService {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            pool,
            user_db_dir: user_database::get_user_db_dir(),
            legacy_db_path: legacy_database::get_legacy_db_path(),
        }
    }

    /// A service whose users' databases go in `user_db_dir`.
    #[cfg(test)]
    pub fn with_user_db_dir(pool: SqlitePool, user_db_dir: PathBuf) -> Self {
        Self { pool, user_db_dir, legacy_db_path: legacy_database::get_legacy_db_path() }
    }

    /// The same service, reading the older database at `legacy_db_path`.
    #[cfg(test)]
    pub fn with_legacy_db_path(self, legacy_db_path: PathBuf) -> Self {
        Self { legacy_db_path, ..self }
    }

    /// Called at login, after the password is verified: a user upgrading
    /// from an older version gets their own database now (see
    /// `legacy_database`). Returns the administrator's recovery code when
    /// this login created the administrator's keys.
    pub async fn prepare_user_database(
        &self,
        user: &User,
        password: &str,
    ) -> Result<Option<Zeroizing<String>>, AuthError> {
        Ok(legacy_database::prepare_user_database(
            &self.pool,
            &self.user_db_dir,
            &self.legacy_db_path,
            user.user_id,
            user.role,
            password,
        )
        .await?)
    }

    pub fn user_db_dir(&self) -> &std::path::Path {
        &self.user_db_dir
    }

    /// Authenticate a user with username and password
    ///
    /// # Arguments
    /// * `username` - The username to authenticate
    /// * `password` - The plaintext password to verify
    ///
    /// # Returns
    /// * `Ok(Some(User))` - Authentication successful
    /// * `Ok(None)` - Authentication failed (invalid credentials)
    /// * `Err(AuthError)` - Database or security error
    pub async fn authenticate_user(&self, username: &str, password: &str) -> Result<Option<User>, AuthError> {
        let mut result = sqlx::query(sql_queries::AUTH_GET_USER_BY_NAME)
            .bind(username)
            .fetch_optional(&self.pool)
            .await?;
        // Usernames are stored without surrounding whitespace (latent-scan2
        // C1), so a stray space typed at login falls back to the trimmed
        // name. The exact lookup comes first so an account stored with
        // whitespace by an older build can still log in.
        let trimmed = username.trim();
        if result.is_none() && trimmed != username {
            result = sqlx::query(sql_queries::AUTH_GET_USER_BY_NAME)
                .bind(trimmed)
                .fetch_optional(&self.pool)
                .await?;
        }
        
        if let Some(row) = result {
            let user_id: i64 = row.get("USER_ID");
            let name: String = row.get("NAME");
            let paw: String = row.get("PAW");
            let role: i64 = row.get("ROLE");
            
            // Verify password using Argon2
            let is_valid = verify_password(password, &paw)?;
            
            if is_valid {
                return Ok(Some(User {
                    user_id,
                    name,
                    paw,
                    role,
                }));
            }
        }
        
        Ok(None)
    }

    /// Register the administrator (first-run setup) with their encrypted
    /// database and the key pair that seals every user's database key.
    ///
    /// # Returns
    /// * `Ok(code)` - The recovery code, to show the administrator once
    /// * `Err(AuthError)` - Database, key or security error
    pub async fn register_admin_user(&self, username: &str, password: &str) -> Result<Zeroizing<String>, AuthError> {
        if self.is_common_database_missing().await? {
            return Err(AuthError::CommonDatabaseMissing);
        }
        self.register_with_role(username, password, ROLE_ADMIN).await?
            .ok_or_else(|| AuthError::UserDatabase(UserDatabaseError::NoAdminKeys))
    }

    /// Register a general user (first-run setup) with their encrypted
    /// database. The administrator must be registered first.
    pub async fn register_user(&self, username: &str, password: &str) -> Result<(), AuthError> {
        self.register_with_role(username, password, ROLE_USER).await?;
        Ok(())
    }

    /// The common USERS row and database key go in one transaction of the
    /// common database; the user's USERS row, default categories and NONE
    /// account go in one transaction of the user's new database, which is
    /// committed first. The common transaction only commits once that
    /// succeeded, and a failure removes the new file, so no user is left
    /// without a usable database (latent-audit L26). Returns the recovery
    /// code when the administrator's keys were created.
    async fn register_with_role(
        &self,
        username: &str,
        password: &str,
        role: i64,
    ) -> Result<Option<Zeroizing<String>>, AuthError> {
        validate_registration_username(username)?;
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        // Hash password using Argon2
        let password_hash = hash_password(password)?;

        // Per-user salt for the Argon2 encryption-key derivation
        // (services::encryption). Fable-5 review #15 — see the SQL
        // schema comment for the full rationale.
        let encryption_salt = generate_encryption_salt();

        // PR10 (Fable-5 #33): `AUTH_GET_NEXT_USER_ID` (MAX+1) is fetched
        // *inside* the transaction, so the read and the subsequent INSERT
        // observe the same snapshot.
        let mut tx = self.pool.begin().await?;

        let next_id: i64 = sqlx::query_scalar(sql_queries::AUTH_GET_NEXT_USER_ID)
            .fetch_one(&mut *tx)
            .await?;
        let next_id = user_database::get_free_user_id(&self.user_db_dir, next_id);

        sqlx::query(sql_queries::AUTH_INSERT_USER)
            .bind(next_id)
            .bind(username)
            .bind(&password_hash)
            .bind(role)
            .bind(encryption_salt.as_slice())
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(map_insert_user_error)?;

        let (admin_public_key, recovery_code): ([u8; ADMIN_KEY_LEN], Option<Zeroizing<String>>) =
            if role == ROLE_ADMIN {
                let (public_key, code) =
                    user_database::create_admin_keys(&mut tx, next_id, password).await?;
                (public_key, Some(code))
            } else {
                (user_database::get_admin_public_key(&mut *tx).await?, None)
            };

        let user_db = user_database::create_user_database(
            &mut tx,
            &self.user_db_dir,
            next_id,
            password,
            &admin_public_key,
        ).await?;
        let role_label = if role == ROLE_ADMIN { "admin" } else { "user" };
        let seeded = async {
            let mut user_tx = user_db.pool().begin().await?;
            sqlx::query(sql_queries::AUTH_INSERT_USER)
                .bind(next_id)
                .bind(username)
                .bind(&password_hash)
                .bind(role)
                .bind(encryption_salt.as_slice())
                .bind(&now)
                .execute(&mut *user_tx)
                .await?;
            seed_new_user_in_tx(&mut user_tx, next_id, role_label).await?;
            user_tx.commit().await?;
            Ok::<(), AuthError>(())
        }.await;
        user_db.close().await;

        let committed = match seeded {
            Ok(()) => tx.commit().await.map_err(AuthError::from),
            Err(e) => Err(e),
        };
        if let Err(e) = committed {
            user_database::remove_user_database_files(&self.user_db_dir, next_id)?;
            return Err(e);
        }

        Ok(recovery_code)
    }

    /// Check if any users exist in the database
    ///
    /// # Returns
    /// * `Ok(true)` - Users exist
    /// * `Ok(false)` - No users exist or table doesn't exist
    /// * `Err(AuthError)` - Database error
    /// No users, but user database files exist: the common database was
    /// lost (or only part of a backup was restored). See
    /// `AuthError::CommonDatabaseMissing`.
    pub async fn is_common_database_missing(&self) -> Result<bool, AuthError> {
        Ok(!self.has_users().await? && user_database::has_user_database_files(&self.user_db_dir))
    }

    pub async fn has_users(&self) -> Result<bool, AuthError> {
        // Check if USERS table exists first
        let table_exists = sqlx::query(sql_queries::AUTH_CHECK_TABLE_EXISTS)
            .fetch_optional(&self.pool)
            .await?;
        
        if table_exists.is_none() {
            return Ok(false);
        }
        
        let count: i64 = sqlx::query_scalar(sql_queries::AUTH_COUNT_USERS)
            .fetch_one(&self.pool)
            .await?;
        Ok(count > 0)
    }

    /// Check if general users (ROLE_USER) exist in the database
    ///
    /// # Returns
    /// * `Ok(true)` - General users exist
    /// * `Ok(false)` - No general users exist
    /// * `Err(AuthError)` - Database error
    pub async fn has_general_users(&self) -> Result<bool, AuthError> {
        let count: i64 = sqlx::query_scalar(sql_queries::AUTH_COUNT_USERS_BY_ROLE)
            .bind(ROLE_USER)
            .fetch_one(&self.pool)
            .await?;
        Ok(count > 0)
    }
}

#[cfg(test)]
#[path = "unit_tests/auth.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/auth.rs"]
mod latent_audit;

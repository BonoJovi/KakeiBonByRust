use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use crate::security::{generate_encryption_salt, hash_password, verify_password, SecurityError};
use crate::consts::{ROLE_ADMIN, ROLE_USER};
use crate::sql_queries;
use crate::services::category;

#[derive(Debug)]
pub struct User {
    pub user_id: i64,
    pub name: String,
    pub paw: String,
    pub role: i64,
}

#[derive(Debug)]
pub enum AuthError {
    DatabaseError(sqlx::Error),
    SecurityError(SecurityError),
    InvalidCredentials,
    /// Invalid username on registration (empty / whitespace-only / too
    /// long) — latent-audit L25.
    Validation(String),
    /// The username is already taken (UNIQUE on USERS.NAME) — latent-audit
    /// L25. Mapped to the same `duplicate_name` code as user management.
    DuplicateUsername,
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::DatabaseError(e) => write!(f, "Database error: {}", e),
            AuthError::SecurityError(e) => write!(f, "Security error: {}", e),
            AuthError::InvalidCredentials => write!(f, "Invalid credentials"),
            AuthError::Validation(msg) => write!(f, "{}", msg),
            AuthError::DuplicateUsername => write!(f, "Username already exists"),
        }
    }
}

impl std::error::Error for AuthError {}

impl From<sqlx::Error> for AuthError {
    fn from(err: sqlx::Error) -> Self {
        AuthError::DatabaseError(err)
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
impl From<AuthError> for crate::api_error::ApiError {
    fn from(err: AuthError) -> Self {
        use crate::api_error::ApiError;
        match err {
            AuthError::InvalidCredentials => ApiError::auth_invalid_credentials(),
            AuthError::DatabaseError(e) => ApiError::database(e.to_string()),
            AuthError::SecurityError(e) => ApiError::validation(e.to_string()),
            AuthError::Validation(msg) => ApiError::validation(msg),
            AuthError::DuplicateUsername => ApiError::duplicate_name("User"),
        }
    }
}

/// Validate a username for registration with the same rule user
/// management applies (latent-audit L25).
fn validate_registration_username(username: &str) -> Result<(), AuthError> {
    crate::validation::validate_username(
        crate::services::user_management::USERNAME_LABEL,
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
    pool: SqlitePool,
}

impl AuthService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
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
            let user_id: i64 = row.get(0);
            let name: String = row.get(1);
            let paw: String = row.get(2);
            let role: i64 = row.get(3);
            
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

    /// Register a new admin user (first user)
    ///
    /// # Arguments
    /// * `username` - The username for the admin user
    /// * `password` - The plaintext password (will be hashed)
    ///
    /// # Returns
    /// * `Ok(())` - User registered successfully
    /// * `Err(AuthError)` - Database or security error
    pub async fn register_admin_user(&self, username: &str, password: &str) -> Result<(), AuthError> {
        validate_registration_username(username)?;
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        // Hash password using Argon2
        let password_hash = hash_password(password)?;

        // Per-user salt for the Argon2 encryption-key derivation
        // (services::encryption). Fable-5 review #15 — see the SQL
        // schema comment for the full rationale.
        let encryption_salt = generate_encryption_salt();

        // PR10 (Fable-5 #33): `AUTH_GET_NEXT_USER_ID` (MAX+1) is fetched
        // *inside* the transaction now, so the read and the subsequent
        // INSERT observe the same snapshot. The old shape read from the
        // pool before `begin()`, leaving a small window where a
        // concurrent registrar could take the same id — SQLite's PRIMARY
        // KEY would then surface the conflict as an insert error rather
        // than silently corrupt data, but tightening the atomicity is
        // still the right shape for a single-desktop app.
        let mut tx = self.pool.begin().await?;

        let next_id: i64 = sqlx::query_scalar(sql_queries::AUTH_GET_NEXT_USER_ID)
            .fetch_one(&mut *tx)
            .await?;

        sqlx::query(sql_queries::AUTH_INSERT_USER)
            .bind(next_id)  // Use auto-incremented ID instead of hardcoded 1
            .bind(username)
            .bind(password_hash)
            .bind(ROLE_ADMIN)
            .bind(encryption_salt.as_slice())
            .bind(now)
            .execute(&mut *tx)
            .await
            .map_err(map_insert_user_error)?;
        
        // Seed in the same transaction, so the admin, its default categories
        // and its NONE account are created together or not at all. Seeding
        // after a separate commit left an unusable admin behind whenever it
        // failed (or the app stopped in between), and setup then refused to
        // run again (latent-audit L26).
        seed_new_user_in_tx(&mut tx, next_id, "admin").await?;
        tx.commit().await?;

        Ok(())
    }

    /// Register a new general user
    ///
    /// # Arguments
    /// * `username` - The username for the user
    /// * `password` - The plaintext password (will be hashed)
    ///
    /// # Returns
    /// * `Ok(())` - User registered successfully
    /// * `Err(AuthError)` - Database or security error
    pub async fn register_user(&self, username: &str, password: &str) -> Result<(), AuthError> {
        validate_registration_username(username)?;
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        // Hash password using Argon2
        let password_hash = hash_password(password)?;

        // Per-user Argon2 encryption salt (Fable-5 review #15).
        let encryption_salt = generate_encryption_salt();

        // PR10 (Fable-5 #33): same in-transaction id lookup as
        // register_admin_user above — the MAX+1 read now shares the
        // snapshot with the INSERT that consumes it.
        let mut tx = self.pool.begin().await?;

        let result = sqlx::query(sql_queries::AUTH_GET_NEXT_USER_ID)
            .fetch_one(&mut *tx)
            .await?;

        let next_id: i64 = result.get(0);

        sqlx::query(sql_queries::AUTH_INSERT_USER)
            .bind(next_id)
            .bind(username)
            .bind(password_hash)
            .bind(ROLE_USER)
            .bind(encryption_salt.as_slice())
            .bind(now)
            .execute(&mut *tx)
            .await
            .map_err(map_insert_user_error)?;
        
        // Seed in the same transaction (latent-audit L26), see
        // register_admin_user.
        seed_new_user_in_tx(&mut tx, next_id, "user").await?;
        tx.commit().await?;

        Ok(())
    }

    /// Check if any users exist in the database
    ///
    /// # Returns
    /// * `Ok(true)` - Users exist
    /// * `Ok(false)` - No users exist or table doesn't exist
    /// * `Err(AuthError)` - Database error
    pub async fn has_users(&self) -> Result<bool, AuthError> {
        // Check if USERS table exists first
        let table_exists = sqlx::query(sql_queries::AUTH_CHECK_TABLE_EXISTS)
            .fetch_optional(&self.pool)
            .await?;
        
        if table_exists.is_none() {
            return Ok(false);
        }
        
        let result = sqlx::query(sql_queries::AUTH_COUNT_USERS)
            .fetch_one(&self.pool)
            .await?;
        
        let count: i64 = result.get(0);
        Ok(count > 0)
    }

    /// Check if general users (ROLE_USER) exist in the database
    ///
    /// # Returns
    /// * `Ok(true)` - General users exist
    /// * `Ok(false)` - No general users exist
    /// * `Err(AuthError)` - Database error
    pub async fn has_general_users(&self) -> Result<bool, AuthError> {
        let result = sqlx::query(sql_queries::AUTH_COUNT_USERS_BY_ROLE)
            .bind(ROLE_USER)
            .fetch_one(&self.pool)
            .await?;
        
        let count: i64 = result.get(0);
        Ok(count > 0)
    }
}

#[cfg(test)]
#[path = "unit_tests/auth.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/auth.rs"]
mod latent_audit;

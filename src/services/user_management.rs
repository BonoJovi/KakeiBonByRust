use std::path::PathBuf;
use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use crate::services::key_store;
use crate::user_database::{self, UserDatabaseError};
use crate::api_error::ApiError;
use crate::security::{generate_encryption_salt, hash_password, verify_password, SecurityError};
use crate::consts::{ROLE_ADMIN, ROLE_USER, USER_ENTITY_LABEL, USERNAME_LABEL};
use crate::sql_queries;
use super::encryption::EncryptionService;
pub use crate::types::user_management::{UserInfo, UserManagementError};

impl std::fmt::Display for UserManagementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UserManagementError::DatabaseError(e) => write!(f, "Database error: {}", e),
            UserManagementError::SecurityError(e) => write!(f, "Security error: {}", e),
            UserManagementError::UserNotFound => write!(f, "User not found"),
            UserManagementError::AdminUserCannotBeDeleted => write!(f, "Admin user cannot be deleted"),
            UserManagementError::LastGeneralUser => write!(f, "The last general user cannot be deleted"),
            UserManagementError::InvalidRole => write!(f, "Invalid role"),
            UserManagementError::DuplicateUsername => write!(f, "Username already exists"),
            UserManagementError::OldPasswordIncorrect => write!(f, "Current password is incorrect"),
            UserManagementError::EncryptedDataPresent => write!(
                f,
                "The password cannot be reset because the user has encrypted data"
            ),
            UserManagementError::Validation(message) => write!(f, "{}", message),
            UserManagementError::UserDatabase(e) => write!(f, "{}", e),
        }
    }
}

/// USERS.NAME guard.
///
/// - Rejects an empty / whitespace-only name (latent-audit M13): the login
///   form cannot submit a blank username, so such a user could never log
///   in again — including the admin, with no recovery path.
/// - Issue #37 Phase 2-3 — length guard. Counts characters, not bytes,
///   mirroring the frontend `maxlength` and char counter.
fn validate_username(username: &str) -> Result<(), UserManagementError> {
    crate::validation::validate_username(USERNAME_LABEL, username)
        .map_err(UserManagementError::Validation)
}


impl std::error::Error for UserManagementError {}

impl From<sqlx::Error> for UserManagementError {
    fn from(err: sqlx::Error) -> Self {
        UserManagementError::DatabaseError(err)
    }
}

impl From<UserDatabaseError> for UserManagementError {
    fn from(err: UserDatabaseError) -> Self {
        UserManagementError::UserDatabase(err)
    }
}

impl From<SecurityError> for UserManagementError {
    fn from(err: SecurityError) -> Self {
        UserManagementError::SecurityError(err)
    }
}

/// Map the domain-specific `UserManagementError` onto the wire-level
/// `ApiError` so tauri command wrappers can `?`-propagate it into a
/// structured `{ code, message, entity? }` payload for the frontend
/// classifier (`res/js/master-crud.js`). Kept as `From` (rather than
/// a bespoke `.map_err`) so wrapper bodies stay one-line — the
/// mapping happens implicitly at the `?` boundary.
///
/// Codes:
///   - `UserNotFound`               → `not_found` (entity="user")
///   - `AdminUserCannotBeDeleted`   → `admin_protected` (entity="user")
///   - `LastGeneralUser`            → `last_general_user`
///   - `EncryptedDataPresent`       → `password_reset_encrypted_data`
///   - `DuplicateUsername`          → `duplicate_name` (entity="user")
///   - `InvalidRole`, `SecurityError`, `Validation(...)` → `validation`
///     (with a message that keeps the original English text for logs)
///   - `DatabaseError`              → `database`
impl From<UserManagementError> for ApiError {
    fn from(err: UserManagementError) -> Self {
        match err {
            UserManagementError::UserNotFound => ApiError::not_found(USER_ENTITY_LABEL),
            UserManagementError::AdminUserCannotBeDeleted => ApiError::admin_protected(USER_ENTITY_LABEL),
            UserManagementError::LastGeneralUser => ApiError::last_general_user(),
            UserManagementError::DuplicateUsername => ApiError::duplicate_name(USER_ENTITY_LABEL),
            UserManagementError::InvalidRole => ApiError::validation("Invalid role"),
            UserManagementError::OldPasswordIncorrect => ApiError::old_password_incorrect(),
            UserManagementError::EncryptedDataPresent => ApiError::password_reset_encrypted_data(),
            UserManagementError::Validation(message) => ApiError::validation(message),
            UserManagementError::SecurityError(e) => ApiError::validation(e.to_string()),
            UserManagementError::DatabaseError(e) => ApiError::database(e.to_string()),
            UserManagementError::UserDatabase(e) => ApiError::database(e.to_string()),
        }
    }
}

pub struct UserManagementService {
    /// The common database.
    pool: SqlitePool,
    /// Where each user's encrypted database file goes.
    user_db_dir: PathBuf,
    encryption_service: EncryptionService,
}

impl UserManagementService {
    pub fn new(pool: SqlitePool) -> Self {
        let encryption_service = EncryptionService::new(pool.clone());
        Self { pool, user_db_dir: user_database::get_user_db_dir(), encryption_service }
    }

    pub fn user_db_dir(&self) -> &std::path::Path {
        &self.user_db_dir
    }

    /// Get all users
    pub async fn list_users(&self) -> Result<Vec<UserInfo>, UserManagementError> {
        let rows = sqlx::query(sql_queries::USER_LIST_USERS)
            .fetch_all(&self.pool)
            .await?;

        let users = rows.into_iter().map(|row| {
            UserInfo {
                user_id: row.get("USER_ID"),
                name: row.get("NAME"),
                role: row.get("ROLE"),
                entry_dt: row.get("ENTRY_DT"),
                update_dt: row.get("UPDATE_DT"),
            }
        }).collect();

        Ok(users)
    }

    /// Get user by ID
    pub async fn get_user(&self, user_id: i64) -> Result<UserInfo, UserManagementError> {
        let row = sqlx::query(sql_queries::USER_GET_BY_ID)
            .bind(user_id)
            .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(UserInfo {
                user_id: row.get("USER_ID"),
                name: row.get("NAME"),
                role: row.get("ROLE"),
                entry_dt: row.get("ENTRY_DT"),
                update_dt: row.get("UPDATE_DT"),
            }),
            None => Err(UserManagementError::UserNotFound),
        }
    }

    /// Register a new general user
    pub async fn register_general_user(
        &self,
        username: &str,
        password: &str,
    ) -> Result<i64, UserManagementError> {
        validate_username(username)?;

        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let count: i64 = sqlx::query_scalar(sql_queries::USER_CHECK_NAME_EXISTS)
            .bind(username)
            .fetch_one(&self.pool)
            .await?;
        if count > 0 {
            return Err(UserManagementError::DuplicateUsername);
        }

        let password_hash = hash_password(password)?;

        // Per-user Argon2 encryption salt (Fable-5 review #15).
        let encryption_salt = generate_encryption_salt();

        // The common USERS row and the database key in one transaction of
        // the common database; the user's USERS row and everything it needs
        // to be usable (unspecified master data + default categories) in one
        // transaction of the new user database, committed first. A failure,
        // or the app stopping midway, must not leave a user without
        // categories, on which every transaction insert fails
        // (latent-audit L26), so the common transaction commits last and a
        // failure removes the new file.
        let mut tx = self.pool.begin().await?;

        let next_id: i64 = sqlx::query_scalar(sql_queries::USER_GET_NEXT_ID)
            .fetch_one(&mut *tx)
            .await?;
        let next_id = user_database::get_free_user_id(&self.user_db_dir, next_id);

        sqlx::query(sql_queries::USER_INSERT)
            .bind(next_id)
            .bind(username)
            .bind(&password_hash)
            .bind(ROLE_USER)
            .bind(encryption_salt.as_slice())
            .bind(&now)
            .execute(&mut *tx)
            .await?;

        let admin_public_key = user_database::get_admin_public_key(&mut *tx).await?;
        let user_db = user_database::create_user_database(
            &mut tx,
            &self.user_db_dir,
            next_id,
            password,
            &admin_public_key,
        ).await?;
        let seeded = async {
            let mut user_tx = user_db.pool().begin().await?;
            sqlx::query(sql_queries::USER_INSERT)
                .bind(next_id)
                .bind(username)
                .bind(&password_hash)
                .bind(ROLE_USER)
                .bind(encryption_salt.as_slice())
                .bind(&now)
                .execute(&mut *user_tx)
                .await?;

            // Insert "Unspecified" master data for the new user
            insert_unspecified_data(&mut user_tx, next_id).await?;

            // Default categories (formerly seeded by the tauri command after
            // this returned, outside any transaction).
            crate::services::category::populate_default_categories_in_tx(&mut user_tx, next_id)
                .await
                .map_err(|e| {
                    UserManagementError::DatabaseError(sqlx::Error::Configuration(
                        format!("Failed to populate default categories: {}", e).into(),
                    ))
                })?;
            user_tx.commit().await?;
            Ok::<(), UserManagementError>(())
        }.await;
        user_db.close().await;

        let committed = match seeded {
            Ok(()) => tx.commit().await.map_err(UserManagementError::from),
            Err(e) => Err(e),
        };
        if let Err(e) = committed {
            user_database::remove_user_database_files(&self.user_db_dir, next_id)?;
            return Err(e);
        }

        Ok(next_id)
    }

    /// Update the username only. The password path is deliberately not
    /// reachable from here (Fable-5 review #1) — every password change
    /// must go through [`change_password_in_tx`] so it is bundled with
    /// re-encryption in a single transaction and never persists a
    /// "new hash + old-key ciphertext" split state (Fable-5 review #5).
    async fn update_username(
        &self,
        user_id: i64,
        new_username: &str,
    ) -> Result<(), UserManagementError> {
        validate_username(new_username)?;
        let _user = self.get_user(user_id).await?;

        let count: i64 = sqlx::query_scalar(sql_queries::USER_CHECK_NAME_EXISTS_EXCLUDING_ID)
            .bind(new_username)
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?;
        if count > 0 {
            return Err(UserManagementError::DuplicateUsername);
        }

        sqlx::query(sql_queries::USER_UPDATE_NAME)
            .bind(new_username)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Update the username inside an existing transaction. Used by the
    /// combined password-change path so the name UPDATE commits with
    /// the re-encryption and the `USERS.PAW` update as one atomic step.
    async fn update_username_in_tx<'c>(
        &self,
        tx: &mut sqlx::Transaction<'c, sqlx::Sqlite>,
        user_id: i64,
        new_username: &str,
    ) -> Result<(), UserManagementError> {
        validate_username(new_username)?;

        let count: i64 = sqlx::query_scalar(sql_queries::USER_CHECK_NAME_EXISTS_EXCLUDING_ID)
            .bind(new_username)
            .bind(user_id)
            .fetch_one(&mut **tx)
            .await?;
        if count > 0 {
            return Err(UserManagementError::DuplicateUsername);
        }

        sqlx::query(sql_queries::USER_UPDATE_NAME)
            .bind(new_username)
            .bind(user_id)
            .execute(&mut **tx)
            .await?;

        Ok(())
    }

    /// Bundled password change: verify the caller's old password, then
    /// atomically store the user's database key (and the administrator's
    /// secret key, for the administrator) wrapped with the new password,
    /// write the new password hash, and — if the caller also asked to
    /// rename the account — update the username, all inside a single
    /// `BEGIN`/`COMMIT`. Any failure (I/O, process kill) rolls the
    /// transaction back so the common database is left with either (old
    /// wrap, old hash) or (new wrap, new hash), never a split that would
    /// lock the user out of their own database (Fable-5 review #5). The optional rename is included because
    /// splitting it into a second transaction would re-introduce a
    /// narrower version of the same window and force the frontend to
    /// issue two invokes for one save.
    async fn change_password_in_tx(
        &self,
        user_id: i64,
        old_password: &str,
        new_password: &str,
        new_username: Option<&str>,
    ) -> Result<(), UserManagementError> {
        // Validate the new username up front so we fail before touching
        // any encrypted rows on validation errors.
        if let Some(name) = new_username {
            validate_username(name)?;
        }

        // Verify old password against the current hash.
        let current_hash: String = sqlx::query_scalar(sql_queries::USER_GET_PASSWORD_BY_ID)
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?;
        if !verify_password(old_password, &current_hash)? {
            return Err(UserManagementError::OldPasswordIncorrect);
        }

        // Hash the new password outside the tx (Argon2 is CPU-heavy;
        // holding the tx open while it runs would extend lock windows
        // for no correctness benefit).
        let password_hash = hash_password(new_password)?;

        // The user's database key, and the administrator's secret key when
        // this is the administrator, wrapped with the new password. The key
        // itself does not change, so nothing in the user's database needs
        // rewriting.
        let user_key_wrap = user_database::rewrap_user_database_key(
            &self.pool, user_id, old_password, new_password,
        ).await?;
        let admin_secret_wrap = user_database::rewrap_admin_secret_key(
            &self.pool, user_id, old_password, new_password,
        ).await?;

        let mut tx = self.pool.begin().await?;

        key_store::update_user_password_wrap(&mut *tx, user_id, &user_key_wrap).await?;
        if let Some(wrap) = &admin_secret_wrap {
            key_store::update_admin_password_wrap(&mut *tx, wrap).await?;
        }

        // Update the password hash in the same tx.
        sqlx::query(sql_queries::USER_UPDATE_PASSWORD)
            .bind(password_hash)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

        // Optionally update the username in the same tx.
        if let Some(name) = new_username {
            self.update_username_in_tx(&mut tx, user_id, name).await?;
        }

        tx.commit().await?;
        Ok(())
    }

    /// Update general user (only for ROLE_USER). Rename only — password
    /// changes must go through
    /// [`update_general_user_with_password`].
    pub async fn update_general_user(
        &self,
        user_id: i64,
        new_username: Option<&str>,
    ) -> Result<(), UserManagementError> {
        let user = self.get_user(user_id).await?;
        if user.role != ROLE_USER {
            return Err(UserManagementError::InvalidRole);
        }

        if let Some(name) = new_username {
            self.update_username(user_id, name).await?;
        }
        Ok(())
    }

    /// Update general user with password change (verifies the old
    /// password and re-encrypts every encrypted field atomically).
    /// `new_password` is optional so callers can rename the account
    /// while still authenticating with the old password.
    pub async fn update_general_user_with_password(
        &self,
        user_id: i64,
        old_password: &str,
        new_username: Option<&str>,
        new_password: Option<&str>,
    ) -> Result<(), UserManagementError> {
        let user = self.get_user(user_id).await?;
        if user.role != ROLE_USER {
            return Err(UserManagementError::InvalidRole);
        }

        match new_password {
            Some(new_password) => {
                self.change_password_in_tx(user_id, old_password, new_password, new_username).await
            }
            None => {
                // No password change — still verify the old password so
                // this entry point cannot be used to rename an account
                // without proving knowledge of the current password.
                let current_hash: String = sqlx::query_scalar(sql_queries::USER_GET_PASSWORD_BY_ID)
                    .bind(user_id)
                    .fetch_one(&self.pool)
                    .await?;
                if !verify_password(old_password, &current_hash)? {
                    // Same variant as the change_password_in_tx path so the
                    // rename-only branch classifies as
                    // `old_password_incorrect` too — otherwise a wrong
                    // current password produces `validation` here and
                    // `old_password_incorrect` in the password-change
                    // branch (CodeRabbit review on #123).
                    return Err(UserManagementError::OldPasswordIncorrect);
                }
                if let Some(name) = new_username {
                    self.update_username(user_id, name).await?;
                }
                Ok(())
            }
        }
    }

    /// Set a new password for a general user who forgot theirs, without
    /// their current password (latent-audit L23). Only an administrator
    /// may call this; the command checks the session. An optional rename
    /// is saved in the same transaction, like the self-service path.
    ///
    /// Encrypted values are keyed by the user's password. Without the old
    /// password they cannot be re-encrypted, so a user who has any is
    /// refused (`EncryptedDataPresent`) instead of losing that data.
    pub async fn reset_general_user_password(
        &self,
        user_id: i64,
        new_password: &str,
        new_username: Option<&str>,
    ) -> Result<(), UserManagementError> {
        let user = self.get_user(user_id).await?;
        if user.role != ROLE_USER {
            return Err(UserManagementError::InvalidRole);
        }
        if let Some(name) = new_username {
            validate_username(name)?;
        }

        // Hash outside the tx (Argon2 is CPU-heavy), as change_password_in_tx does.
        let password_hash = hash_password(new_password)?;

        let mut tx = self.pool.begin().await?;
        // Checked in the same transaction as the update, so an encrypted
        // value written in between cannot end up under the new password.
        let has_encrypted_values = self
            .encryption_service
            .user_has_encrypted_values_in_tx(&mut tx, user_id)
            .await
            .map_err(|e| UserManagementError::Validation(format!("Encrypted data check failed: {}", e)))?;
        if has_encrypted_values {
            return Err(UserManagementError::EncryptedDataPresent);
        }
        sqlx::query(sql_queries::USER_UPDATE_PASSWORD)
            .bind(password_hash)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        if let Some(name) = new_username {
            self.update_username_in_tx(&mut tx, user_id, name).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Update admin user (only for ROLE_ADMIN). Rename only — password
    /// changes must go through
    /// [`update_admin_user_with_password`].
    pub async fn update_admin_user(
        &self,
        user_id: i64,
        new_username: Option<&str>,
    ) -> Result<(), UserManagementError> {
        let user = self.get_user(user_id).await?;
        if user.role != ROLE_ADMIN {
            return Err(UserManagementError::InvalidRole);
        }

        if let Some(name) = new_username {
            self.update_username(user_id, name).await?;
        }
        Ok(())
    }

    /// Update admin user with password change (see
    /// [`update_general_user_with_password`] for the atomicity
    /// contract).
    pub async fn update_admin_user_with_password(
        &self,
        user_id: i64,
        old_password: &str,
        new_username: Option<&str>,
        new_password: Option<&str>,
    ) -> Result<(), UserManagementError> {
        let user = self.get_user(user_id).await?;
        if user.role != ROLE_ADMIN {
            return Err(UserManagementError::InvalidRole);
        }

        match new_password {
            Some(new_password) => {
                self.change_password_in_tx(user_id, old_password, new_password, new_username).await
            }
            None => {
                let current_hash: String = sqlx::query_scalar(sql_queries::USER_GET_PASSWORD_BY_ID)
                    .bind(user_id)
                    .fetch_one(&self.pool)
                    .await?;
                if !verify_password(old_password, &current_hash)? {
                    // Same variant as the change_password_in_tx path so the
                    // rename-only branch classifies as
                    // `old_password_incorrect` too — otherwise a wrong
                    // current password produces `validation` here and
                    // `old_password_incorrect` in the password-change
                    // branch (CodeRabbit review on #123).
                    return Err(UserManagementError::OldPasswordIncorrect);
                }
                if let Some(name) = new_username {
                    self.update_username(user_id, name).await?;
                }
                Ok(())
            }
        }
    }

    /// Delete a general user
    pub async fn delete_general_user(&self, user_id: i64) -> Result<(), UserManagementError> {
        let user = self.get_user(user_id).await?;
        
        if user.role == ROLE_ADMIN {
            return Err(UserManagementError::AdminUserCannotBeDeleted);
        }
        
        if user.role != ROLE_USER {
            return Err(UserManagementError::InvalidRole);
        }
        
        // One transaction: the USERS delete cascades to every table with an
        // FK to USERS (transactions, accounts, masters, ...), but the
        // category tables have none and must be removed explicitly — else a
        // later user reusing this USER_ID (MAX + 1) inherits them
        // (latent-audit M3). USERS goes first so the cascaded transactions
        // no longer reference CATEGORY1 when it is deleted.
        let mut tx = self.pool.begin().await?;
        // Keep at least one general user (scan2-C5). Counted inside the
        // transaction so the check and the delete see the same rows.
        let general_users: i64 = sqlx::query_scalar(sql_queries::AUTH_COUNT_USERS_BY_ROLE)
            .bind(ROLE_USER)
            .fetch_one(&mut *tx)
            .await?;
        if general_users <= 1 {
            return Err(UserManagementError::LastGeneralUser);
        }
        sqlx::query(sql_queries::USER_DELETE)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        for sql in sql_queries::USER_DELETE_CATEGORIES {
            sqlx::query(sql).bind(user_id).execute(&mut *tx).await?;
        }
        // The USERS delete also cascades to the user's database key.
        tx.commit().await?;

        // The user is gone once the commit succeeds. Their database file no
        // longer opens without the deleted key; removing it is tidying, so a
        // failure is logged instead of reported. A later user given the same
        // USER_ID removes a leftover file before creating theirs.
        if let Err(e) = user_database::remove_user_database_files(&self.user_db_dir, user_id) {
            log::warn!("Could not remove the database file of deleted user {}: {}", user_id, e);
        }

        Ok(())
    }
}

/// Insert "Unspecified" master data for a new user, inside the caller's
/// registration transaction.
async fn insert_unspecified_data(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
) -> Result<(), UserManagementError> {
    // Insert "Unspecified" account
    sqlx::query(sql_queries::INSERT_UNSPECIFIED_ACCOUNT)
        .bind(user_id)
        .execute(&mut **tx)
        .await?;

    // Insert "Unspecified" CATEGORY2 for each CATEGORY1
    sqlx::query(sql_queries::INSERT_UNSPECIFIED_CATEGORY2)
        .bind(user_id)
        .execute(&mut **tx)
        .await?;

    // Insert "Unspecified" CATEGORY3 for each CATEGORY2
    sqlx::query(sql_queries::INSERT_UNSPECIFIED_CATEGORY3)
        .bind(user_id)
        .execute(&mut **tx)
        .await?;

    Ok(())
}

#[cfg(test)]
#[path = "unit_tests/user_management.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/user_management.rs"]
mod latent_audit;

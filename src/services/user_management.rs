use std::path::PathBuf;
use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use crate::services::key_store;
use crate::user_database::{self, UserDatabaseError};
use crate::legacy_database;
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
            UserManagementError::RecoveryCodeIncorrect => write!(f, "Invalid name or recovery code"),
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
            UserManagementError::RecoveryCodeIncorrect => ApiError::auth_invalid_credentials(),
        }
    }
}

pub struct UserManagementService {
    /// The common database.
    pool: SqlitePool,
    /// Where each user's encrypted database file goes.
    user_db_dir: PathBuf,
    /// The single database of older versions, read until every user's
    /// rows have moved to their own file.
    legacy_db_path: PathBuf,
    encryption_service: EncryptionService,
}

impl UserManagementService {
    pub fn new(pool: SqlitePool) -> Self {
        let encryption_service = EncryptionService::new(pool.clone());
        Self {
            pool,
            user_db_dir: user_database::get_user_db_dir(),
            legacy_db_path: legacy_database::get_legacy_db_path(),
            encryption_service,
        }
    }

    /// The same service, with users' databases in `user_db_dir`.
    #[cfg(test)]
    pub fn with_user_db_dir(self, user_db_dir: PathBuf) -> Self {
        Self { user_db_dir, ..self }
    }

    /// The same service, reading the older database at `legacy_db_path`.
    #[cfg(test)]
    pub fn with_legacy_db_path(self, legacy_db_path: PathBuf) -> Self {
        Self { legacy_db_path, ..self }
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

        // Saving the same password again changes nothing: in particular it
        // must not clear the notice of a password the administrator set.
        if new_password == old_password {
            let mut tx = self.pool.begin().await?;
            if let Some(name) = new_username {
                self.update_username_in_tx(&mut tx, user_id, name).await?;
            }
            tx.commit().await?;
            return Ok(());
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
    /// may call this; the command checks the session and passes the
    /// administrator's secret key, opened at their login. An optional
    /// rename is saved in the same transaction, like the self-service path.
    ///
    /// The user's database key is opened from the copy sealed for the
    /// administrator and wrapped with the new password; the data itself is
    /// never opened. The reset is recorded (who, whose, when), and the
    /// user is told at each login until they set a password of their own.
    pub async fn reset_general_user_password(
        &self,
        admin: &crate::types::session::User,
        admin_secret_key: &[u8; crate::consts::ADMIN_KEY_LEN],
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
        let has_database_key = key_store::get_user_database_key(&self.pool, user_id).await?.is_some();
        let rewrapped_key = if has_database_key {
            Some(user_database::rewrap_user_database_key_as_admin(
                &self.pool, user_id, admin_secret_key, new_password,
            ).await?)
        } else {
            None
        };
        let reset_dt = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let mut tx = self.pool.begin().await?;
        // The administrator's name as it is now: they may have renamed
        // themselves since logging in, and the record cannot be corrected.
        let admin_name: String = sqlx::query_scalar(sql_queries::USER_GET_NAME_BY_ID)
            .bind(admin.user_id)
            .fetch_one(&mut *tx)
            .await?;
        // A user who has not logged in since the upgrade still has their
        // rows in the older database: they move now, with the new password.
        // The moved file keeps its moving name until the commit; if any
        // step fails before that, it is discarded with the rollback.
        let saved = async {
            let user_key_wrap = match rewrapped_key {
                Some(wrap) => wrap,
                None => {
                    let admin_public_key = user_database::get_admin_public_key(&mut *tx).await?;
                    legacy_database::move_legacy_user_data(
                        &mut tx, &self.user_db_dir, &self.legacy_db_path, user_id, new_password, &admin_public_key,
                    ).await?
                }
            };
            sqlx::query(sql_queries::USER_UPDATE_PASSWORD)
                .bind(password_hash)
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
            key_store::reset_user_password_wrap(&mut *tx, user_id, &user_key_wrap, &reset_dt).await?;
            key_store::add_password_reset_log(&mut *tx, &key_store::PasswordResetLogEntry {
                log_id: 0,
                admin_user_id: admin.user_id,
                admin_name,
                target_user_id: user_id,
                target_name: user.name.clone(),
                reset_dt,
            }).await?;
            if let Some(name) = new_username {
                self.update_username_in_tx(&mut tx, user_id, name).await?;
            }
            tx.commit().await?;
            Ok::<(), UserManagementError>(())
        }.await;
        if has_database_key {
            return saved;
        }
        if let Err(e) = saved {
            user_database::discard_moved_user_database(&self.user_db_dir, user_id)?;
            return Err(e);
        }
        user_database::finish_moved_user_database(&self.user_db_dir, user_id)?;
        legacy_database::remove_legacy_database_if_all_moved(&self.pool, &self.legacy_db_path).await;
        Ok(())
    }

    /// The administrator forgot their password: the recovery code shown at
    /// setup opens the administrator's secret key, which opens their own
    /// sealed database key. Both are wrapped with the new password, and the
    /// use of the code is recorded like any reset.
    pub async fn reset_admin_password_with_recovery_code(
        &self,
        username: &str,
        recovery_code: &str,
        new_password: &str,
    ) -> Result<(), UserManagementError> {
        // Exact name first, as at login: an administrator stored with
        // surrounding whitespace by an older build must still be found.
        let mut row = sqlx::query(sql_queries::AUTH_GET_USER_BY_NAME)
            .bind(username)
            .fetch_optional(&self.pool)
            .await?;
        if row.is_none() && username.trim() != username {
            row = sqlx::query(sql_queries::AUTH_GET_USER_BY_NAME)
                .bind(username.trim())
                .fetch_optional(&self.pool)
                .await?;
        }
        let row = row.ok_or(UserManagementError::RecoveryCodeIncorrect)?;
        let admin_id: i64 = row.get("USER_ID");
        let admin_name: String = row.get("NAME");
        let admin_keys = key_store::get_admin_keys(&self.pool)
            .await?
            .filter(|admin_keys| admin_keys.user_id == admin_id)
            .ok_or(UserManagementError::RecoveryCodeIncorrect)?;
        let admin_secret_key = user_database::open_admin_secret_key_with_recovery_code(&admin_keys, recovery_code)
            .map_err(|e| match e {
                UserDatabaseError::Key(crate::database_key::DatabaseKeyError::WrongSecret) => {
                    UserManagementError::RecoveryCodeIncorrect
                }
                other => UserManagementError::UserDatabase(other),
            })?;

        let password_hash = hash_password(new_password)?;
        let user_key_wrap = user_database::rewrap_user_database_key_as_admin(
            &self.pool, admin_id, &admin_secret_key, new_password,
        ).await?;
        let admin_secret_wrap = user_database::wrap_admin_secret_key(admin_id, &admin_secret_key, new_password)?;
        let reset_dt = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let mut tx = self.pool.begin().await?;
        sqlx::query(sql_queries::USER_UPDATE_PASSWORD)
            .bind(password_hash)
            .bind(admin_id)
            .execute(&mut *tx)
            .await?;
        key_store::update_user_password_wrap(&mut *tx, admin_id, &user_key_wrap).await?;
        key_store::update_admin_password_wrap(&mut *tx, &admin_secret_wrap).await?;
        key_store::add_password_reset_log(&mut *tx, &key_store::PasswordResetLogEntry {
            log_id: 0,
            admin_user_id: admin_id,
            admin_name: admin_name.clone(),
            target_user_id: admin_id,
            target_name: admin_name,
            reset_dt,
        }).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Every password reset, newest first.
    pub async fn list_password_reset_log(&self) -> Result<Vec<key_store::PasswordResetLogEntry>, UserManagementError> {
        Ok(key_store::list_password_reset_log(&self.pool).await?)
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
        // Read before the delete, which cascades to the key row.
        let has_moved = key_store::get_user_database_key(&mut *tx, user_id).await?.is_some();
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
        // A user deleted before moving still has rows in the older
        // database: remove them, and the whole file if they were the last.
        if !has_moved {
            legacy_database::delete_legacy_user_rows(&self.legacy_db_path, user_id).await;
        }
        legacy_database::remove_legacy_database_if_all_moved(&self.pool, &self.legacy_db_path).await;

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

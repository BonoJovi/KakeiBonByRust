//! Enums and data structs of `services/user_management.rs`.

use crate::types::security::SecurityError;

#[derive(Debug, Clone)]
pub struct UserInfo {
    pub user_id: i64,
    pub name: String,
    pub role: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}

#[derive(Debug)]
pub enum UserManagementError {
    DatabaseError(sqlx::Error),
    SecurityError(SecurityError),
    UserNotFound,
    AdminUserCannotBeDeleted,
    /// scan2-C5 — the only general user cannot be deleted: with none left,
    /// every admin login is sent to the "register user" setup form.
    LastGeneralUser,
    InvalidRole,
    DuplicateUsername,
    /// Fable-5 #1/#5 — the caller-supplied current password did not
    /// verify. Kept as its own variant (rather than a
    /// `SecurityError::InvalidPassword` inside a generic
    /// `SecurityError`) so the `From<UserManagementError> for ApiError`
    /// bridge can map it to a dedicated `old_password_incorrect` code
    /// instead of the generic `validation` bucket.
    OldPasswordIncorrect,
    /// The name is not the administrator's, or the recovery code does not
    /// open the administrator's key. One answer for both, like a login.
    RecoveryCodeIncorrect,
    /// Creating or changing the user's encrypted database failed.
    UserDatabase(crate::types::user_database::UserDatabaseError),
    /// Latent-audit L23 — an administrator cannot set a new password for a
    /// user who has encrypted values: they are keyed by the old password,
    /// which the administrator does not know, so they would become
    /// unreadable.
    EncryptedDataPresent,
    Validation(String),
}

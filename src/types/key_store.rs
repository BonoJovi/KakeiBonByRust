//! Enums and data structs of `services/key_store.rs`.

use serde::Serialize;
use crate::types::database_key::WrappedKey;

/// One user's database key as stored in the common database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserDatabaseKey {
    pub user_id: i64,
    /// The key wrapped with the user's password.
    pub password_wrap: WrappedKey,
    /// The key sealed with the administrator's public key (Base64).
    pub admin_sealed_key: String,
    /// When the administrator last set this user's password, until the
    /// user sets one of their own. The user is told at each login.
    pub password_reset_dt: Option<String>,
}

/// The administrator's key pair as stored: the public key in the clear,
/// the secret key wrapped twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminKeys {
    pub user_id: i64,
    /// Base64 X25519 public key.
    pub public_key: String,
    /// The secret key wrapped with the administrator's password.
    pub password_wrap: WrappedKey,
    /// The secret key wrapped with the recovery code shown at setup.
    pub recovery_wrap: WrappedKey,
}

/// One record of an administrator setting a user's password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PasswordResetLogEntry {
    pub log_id: i64,
    pub admin_user_id: i64,
    pub admin_name: String,
    pub target_user_id: i64,
    pub target_name: String,
    pub reset_dt: String,
}

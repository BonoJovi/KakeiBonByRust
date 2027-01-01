//! Enums and data structs of `services/auth.rs`.

use crate::types::security::SecurityError;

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
    /// Creating or opening the user's encrypted database failed.
    UserDatabase(crate::types::user_database::UserDatabaseError),
    /// No users in the common database, but user database files exist:
    /// the common database was lost. Setup is refused so the user restores
    /// it from a backup instead of starting over by mistake.
    CommonDatabaseMissing,
}

/// What first-run setup returns to the setup screen.
#[derive(serde::Serialize)]
pub struct AdminRegistration {
    /// Shown to the administrator once, to write down. It is the only way
    /// back in if the administrator forgets their password.
    pub recovery_code: String,
}

/// What a successful login returns to the login screen.
#[derive(serde::Serialize)]
pub struct LoginResponse {
    #[serde(flatten)]
    pub user: crate::types::session::User,
    /// When the administrator set this user's password, until the user sets
    /// one of their own. The screen tells the user each time.
    pub password_reset_dt: Option<String>,
    /// Set only at the administrator's first login after upgrading from the
    /// single-database version, which creates the administrator's keys.
    /// Shown once, like the code `register_admin` returns.
    pub recovery_code: Option<String>,
}

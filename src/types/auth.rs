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
}

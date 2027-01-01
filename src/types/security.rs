//! Enums and data structs of `security.rs`.

#[derive(Debug)]
pub enum SecurityError {
    HashError(String),
    VerifyError(String),
    DerivationError(String),
    InvalidPassword(String),
}

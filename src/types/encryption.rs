//! Enums and data structs of `services/encryption.rs`.

use crate::types::security::SecurityError;

#[derive(Debug, Clone)]
pub struct EncryptedField {
    pub field_id: i64,
    pub table_name: String,
    pub column_name: String,
    pub description: Option<String>,
    pub is_active: bool,
}

#[derive(Debug)]
pub enum EncryptionError {
    DatabaseError(sqlx::Error),
    SecurityError(SecurityError),
    DecryptionFailed(String),
    EncryptionFailed(String),
    NoEncryptedFields,
    InvalidIdentifier(String),
    IneligibleField(String),
}

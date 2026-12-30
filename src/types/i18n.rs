//! Enums and data structs of `services/i18n.rs`.

#[derive(Debug)]
pub enum I18nError {
    DatabaseError(sqlx::Error),
    ResourceNotFound(String),
}

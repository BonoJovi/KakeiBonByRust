//! Enums and data structs of `settings.rs`.

#[derive(Debug)]
pub enum SettingsError {
    IoError(std::io::Error),
    JsonError(serde_json::Error),
    EntryNotFound(String),
}

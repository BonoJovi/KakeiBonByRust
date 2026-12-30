use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserSettings {
    #[serde(flatten)]
    entries: HashMap<String, serde_json::Value>,
}

#[derive(Debug)]
pub enum SettingsError {
    IoError(std::io::Error),
    JsonError(serde_json::Error),
    EntryNotFound(String),
}

impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SettingsError::IoError(e) => write!(f, "IO error: {}", e),
            SettingsError::JsonError(e) => write!(f, "JSON error: {}", e),
            SettingsError::EntryNotFound(key) => write!(f, "Entry not found: {}", key),
        }
    }
}

impl std::error::Error for SettingsError {}

impl From<std::io::Error> for SettingsError {
    fn from(err: std::io::Error) -> Self {
        SettingsError::IoError(err)
    }
}

impl From<serde_json::Error> for SettingsError {
    fn from(err: serde_json::Error) -> Self {
        SettingsError::JsonError(err)
    }
}

pub struct SettingsManager {
    settings_path: PathBuf,
    settings: UserSettings,
}

impl SettingsManager {
    /// Create a new SettingsManager instance using the default settings path
    /// derived from the user's home directory.
    pub fn new() -> Result<Self, SettingsError> {
        Self::with_path(Self::get_settings_path())
    }

    /// Create a new SettingsManager bound to a specific settings file path.
    /// Used by `new()` and by tests that need an isolated settings file.
    pub(crate) fn with_path(settings_path: PathBuf) -> Result<Self, SettingsError> {
        if let Some(parent) = settings_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let settings = if settings_path.exists() {
            Self::load_from_file(&settings_path)?
        } else {
            let default_settings = UserSettings::default();
            Self::save_to_file(&settings_path, &default_settings)?;
            default_settings
        };

        Ok(Self {
            settings_path,
            settings,
        })
    }

    /// Get the default settings file path
    fn get_settings_path() -> PathBuf {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());

        PathBuf::from(home)
            .join(".kakeibon")
            .join("KakeiBon.json")
    }
    
    /// Load settings from file.
    ///
    /// An empty file, or one that is not a valid settings object (`null`,
    /// `[]`, truncated JSON after an external edit or a disk error), falls
    /// back to the defaults instead of failing: `SettingsManager::new()`'s
    /// error aborts the app setup, so the app would not launch until the
    /// user deleted the file by hand (latent-audit L28). The unreadable file
    /// is kept next to the original as `<name>.corrupt` so nothing the user
    /// wrote is silently lost; the next save writes a fresh valid file.
    fn load_from_file(path: &PathBuf) -> Result<UserSettings, SettingsError> {
        let content = fs::read_to_string(path)?;
        
        // Handle empty file
        if content.trim().is_empty() {
            return Ok(UserSettings::default());
        }
        
        match serde_json::from_str::<UserSettings>(&content) {
            Ok(settings) => Ok(settings),
            Err(e) => {
                // Defaults are only safe once the original is preserved: the
                // next save replaces the file. If no copy can be made, fail
                // instead of risking the user's settings (CodeRabbit on #150).
                let backup = Self::back_up_corrupt_file(path, &content)?;
                eprintln!(
                    "Settings file {:?} is not valid ({}); using defaults (kept a copy as {:?})",
                    path, e, backup
                );
                Ok(UserSettings::default())
            }
        }
    }

    /// Write the unreadable settings `content` — exactly what failed to
    /// parse, not whatever the file holds by now — to the first free name
    /// among `<name>.corrupt`, `<name>.corrupt.2`, … Each candidate is opened
    /// with `create_new`, so claiming the name and writing it is one step: a
    /// concurrent load can never overwrite a backup another one just made,
    /// and neither the original nor an earlier backup is overwritten
    /// (CodeRabbit on #150). Errors when no backup could be written.
    fn back_up_corrupt_file(path: &PathBuf, content: &str) -> Result<PathBuf, SettingsError> {
        use std::io::Write;

        const MAX_BACKUPS: u32 = 100;
        let mut last_error = None;
        for n in 1..=MAX_BACKUPS {
            let mut name = path.clone().into_os_string();
            name.push(if n == 1 { ".corrupt".to_string() } else { format!(".corrupt.{}", n) });
            let candidate = PathBuf::from(name);
            let file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate);
            match file {
                Ok(mut file) => {
                    file.write_all(content.as_bytes())?;
                    file.sync_all()?;
                    return Ok(candidate);
                }
                // Taken (by a file, a directory, or a concurrent backup).
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => last_error = Some(e),
            }
        }
        Err(SettingsError::IoError(last_error.unwrap_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("no free backup name for corrupt settings file {:?}", path),
            )
        })))
    }

    /// Save settings to file.
    ///
    /// Uses the classic write-tmp-then-rename pattern so a crash (or a
    /// kill, or a disk-full) mid-write cannot leave a half-written JSON
    /// file at `path`. Before this change, `fs::write` truncated the
    /// target before streaming the new bytes; if the process died between
    /// the truncate and the final flush, subsequent starts would hit a
    /// `JsonError` in `load_from_file` and `SettingsManager::new()` would
    /// error, which `lib.rs` `setup` propagates via `?` — the app then
    /// fails to launch until the user deletes the file by hand.
    ///
    /// The tmp file is created in the *same directory* as `path` because
    /// `fs::rename` is only guaranteed to be atomic when source and
    /// destination share a filesystem (a rename across mounts fails with
    /// `EXDEV` on Linux). On any error the tmp file is best-effort cleaned
    /// up so we don't accumulate `.tmp` cruft next to the real settings.
    fn save_to_file(path: &PathBuf, settings: &UserSettings) -> Result<(), SettingsError> {
        // Ensure directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(settings)?;

        // Build the sibling tmp path: same directory, filename + ".tmp".
        // `file_name()` returns None only for paths that end in `..`,
        // which settings paths never do, so an empty fallback is fine —
        // the ensuing rename would then fail loudly rather than silently
        // corrupting anything.
        let mut tmp_path = path.clone();
        let mut tmp_name = path
            .file_name()
            .unwrap_or_default()
            .to_os_string();
        tmp_name.push(".tmp");
        tmp_path.set_file_name(tmp_name);

        if let Err(e) = fs::write(&tmp_path, &content) {
            let _ = fs::remove_file(&tmp_path);
            return Err(SettingsError::IoError(e));
        }

        if let Err(e) = fs::rename(&tmp_path, path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(SettingsError::IoError(e));
        }

        Ok(())
    }
    
    /// Reload settings from file
    pub fn reload(&mut self) -> Result<(), SettingsError> {
        self.settings = Self::load_from_file(&self.settings_path)?;
        Ok(())
    }
    
    /// Save current settings to file
    pub fn save(&self) -> Result<(), SettingsError> {
        Self::save_to_file(&self.settings_path, &self.settings)
    }
    
    /// Get a setting value by key
    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.settings.entries.get(key)
    }
    
    /// Get a setting value as a specific type
    pub fn get_as<T: serde::de::DeserializeOwned>(&self, key: &str) -> Result<T, SettingsError> {
        let value = self.settings.entries.get(key)
            .ok_or_else(|| SettingsError::EntryNotFound(key.to_string()))?;
        
        serde_json::from_value(value.clone())
            .map_err(|e| SettingsError::JsonError(e))
    }
    
    /// Get a string value
    pub fn get_string(&self, key: &str) -> Result<String, SettingsError> {
        self.get_as::<String>(key)
    }
    
    /// Get an integer value
    pub fn get_int(&self, key: &str) -> Result<i64, SettingsError> {
        self.get_as::<i64>(key)
    }
    
    /// Get a boolean value
    pub fn get_bool(&self, key: &str) -> Result<bool, SettingsError> {
        self.get_as::<bool>(key)
    }
    
    /// Set a setting value
    pub fn set<T: serde::Serialize>(&mut self, key: &str, value: T) -> Result<(), SettingsError> {
        let json_value = serde_json::to_value(value)?;
        self.settings.entries.insert(key.to_string(), json_value);
        Ok(())
    }
    
    /// Remove a setting
    pub fn remove(&mut self, key: &str) -> Option<serde_json::Value> {
        self.settings.entries.remove(key)
    }
    
    /// Check if a key exists
    pub fn contains_key(&self, key: &str) -> bool {
        self.settings.entries.contains_key(key)
    }
    
    /// Get all keys
    pub fn keys(&self) -> Vec<String> {
        self.settings.entries.keys().cloned().collect()
    }
}

#[cfg(test)]
#[path = "unit_tests/settings.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/settings.rs"]
mod latent_audit;

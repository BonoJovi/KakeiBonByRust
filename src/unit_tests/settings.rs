use super::*;
use tempfile::TempDir;

fn make_test_path() -> (PathBuf, TempDir) {
    let temp_dir = TempDir::new().expect("create temp_dir");
    let path = temp_dir.path().join(".kakeibon").join("KakeiBon.json");
    (path, temp_dir)
}

#[test]
fn test_settings_manager_creation() {
    let (path, _temp) = make_test_path();
    let manager = SettingsManager::with_path(path).unwrap();
    assert!(manager.settings_path.exists());
}

#[test]
fn test_get_and_set_string() {
    let (path, _temp) = make_test_path();
    let mut manager = SettingsManager::with_path(path).unwrap();

    manager.set("username", "test_user").unwrap();
    let username = manager.get_string("username").unwrap();
    assert_eq!(username, "test_user");
}

#[test]
fn test_get_and_set_int() {
    let (path, _temp) = make_test_path();
    let mut manager = SettingsManager::with_path(path).unwrap();

    manager.set("age", 25).unwrap();
    let age = manager.get_int("age").unwrap();
    assert_eq!(age, 25);
}

#[test]
fn test_get_and_set_bool() {
    let (path, _temp) = make_test_path();
    let mut manager = SettingsManager::with_path(path).unwrap();

    manager.set("enabled", true).unwrap();
    let enabled = manager.get_bool("enabled").unwrap();
    assert!(enabled);
}

#[test]
fn test_save_and_reload() {
    let (path, _temp) = make_test_path();

    {
        let mut manager = SettingsManager::with_path(path.clone()).unwrap();
        manager.set("font_size", "medium").unwrap();
        manager.save().unwrap();
    } // manager is dropped here

    // Re-open the same settings file (simulates app restart)
    let manager2 = SettingsManager::with_path(path).unwrap();
    let font_size = manager2.get_string("font_size").unwrap();
    assert_eq!(font_size, "medium");
}

#[test]
fn test_remove_entry() {
    let (path, _temp) = make_test_path();
    let mut manager = SettingsManager::with_path(path).unwrap();
    manager.set("temp_key", "temp_value").unwrap();

    assert!(manager.contains_key("temp_key"));

    manager.remove("temp_key");
    assert!(!manager.contains_key("temp_key"));
}

#[test]
fn test_entry_not_found() {
    let (path, _temp) = make_test_path();
    let manager = SettingsManager::with_path(path).unwrap();
    let result = manager.get_string("nonexistent");

    assert!(result.is_err());
    match result {
        Err(SettingsError::EntryNotFound(key)) => assert_eq!(key, "nonexistent"),
        _ => panic!("Expected EntryNotFound error"),
    }
}

#[test]
fn test_complex_type() {
    #[derive(Serialize, Deserialize, PartialEq, Debug)]
    struct WindowSettings {
        width: i32,
        height: i32,
        maximized: bool,
    }

    let (path, _temp) = make_test_path();
    let mut manager = SettingsManager::with_path(path).unwrap();
    let window_settings = WindowSettings {
        width: 1920,
        height: 1080,
        maximized: false,
    };

    manager.set("window", &window_settings).unwrap();
    let loaded: WindowSettings = manager.get_as("window").unwrap();

    assert_eq!(loaded, window_settings);
}

#[test]
fn test_keys_list() {
    let (path, _temp) = make_test_path();
    let mut manager = SettingsManager::with_path(path).unwrap();
    manager.set("key1", "value1").unwrap();
    manager.set("key2", "value2").unwrap();
    manager.set("key3", "value3").unwrap();

    let keys = manager.keys();
    assert_eq!(keys.len(), 3);
    assert!(keys.contains(&"key1".to_string()));
    assert!(keys.contains(&"key2".to_string()));
    assert!(keys.contains(&"key3".to_string()));
}

/// Fable-5 review #10 — `save_to_file` now uses the write-temporary-then-
/// rename pattern. Verify that a successful save leaves neither the
/// sibling `.temporary` file behind (would accumulate clutter on every save)
/// nor an incomplete target (would make the next start fail to parse).
#[test]
fn test_save_leaves_no_temporary_sibling_and_target_is_parseable() {
    let (path, _temp) = make_test_path();

    let mut manager = SettingsManager::with_path(path.clone()).unwrap();
    manager.set("language", "ja").unwrap();
    manager.set("font_size", "medium").unwrap();
    manager.save().unwrap();

    // Target exists and is valid JSON round-trippable through the manager.
    assert!(path.exists(), "target settings file should exist after save");
    let reloaded = SettingsManager::with_path(path.clone()).unwrap();
    assert_eq!(reloaded.get_string("language").unwrap(), "ja");
    assert_eq!(reloaded.get_string("font_size").unwrap(), "medium");

    // Sibling `<file>.temporary` must have been renamed away — its presence
    // here would mean either the rename failed silently or the fix
    // regressed to a plain `fs::write`.
    let mut temporary_path = path.clone();
    let mut temporary_name = path.file_name().unwrap().to_os_string();
    temporary_name.push(".tmp");
    temporary_path.set_file_name(temporary_name);
    assert!(
        !temporary_path.exists(),
        "sibling tmp file should not remain after save: {:?}",
        temporary_path,
    );
}

/// Repeated saves must be idempotent w.r.t. filesystem entries — no
/// stray `.temporary` file left after any of them, target parseable every
/// time. Guards against a partial fix that only handled the first
/// save (e.g. temporary cleanup only in an error branch).
#[test]
fn test_repeated_saves_do_not_accumulate_temporary_files() {
    let (path, _temp) = make_test_path();
    let mut manager = SettingsManager::with_path(path.clone()).unwrap();

    for i in 0..5 {
        manager.set("counter", i).unwrap();
        manager.save().unwrap();
    }

    let mut temporary_path = path.clone();
    let mut temporary_name = path.file_name().unwrap().to_os_string();
    temporary_name.push(".tmp");
    temporary_path.set_file_name(temporary_name);
    assert!(!temporary_path.exists(), "no tmp file should be left after 5 saves");

    let reloaded = SettingsManager::with_path(path).unwrap();
    assert_eq!(reloaded.get_int("counter").unwrap(), 4);
}

/// Regression guard: a `.temporary` file left behind from a previous crashed
/// save must not be treated as the real settings by `with_path` / the
/// load path. `with_path` looks at `path`, not `path.temporary`, so the
/// leftover is inert until the next save happens to rename over it —
/// which is fine as long as the previous target (or an empty state)
/// is still valid to load from.
#[test]
fn test_stale_temporary_file_is_not_loaded() {
    let (path, _temp) = make_test_path();

    // Seed a normal settings file with the manager first.
    {
        let mut manager = SettingsManager::with_path(path.clone()).unwrap();
        manager.set("font_size", "small").unwrap();
        manager.save().unwrap();
    }

    // Now plant a corrupted `.temporary` next to it (as if a previous save
    // had crashed after write but before rename).
    let mut temporary_path = path.clone();
    let mut temporary_name = path.file_name().unwrap().to_os_string();
    temporary_name.push(".tmp");
    temporary_path.set_file_name(temporary_name);
    fs::write(&temporary_path, "{ this is not valid json").unwrap();

    // Re-opening the manager must still succeed and read the real file,
    // not the corrupt temporary.
    let manager = SettingsManager::with_path(path.clone()).unwrap();
    assert_eq!(manager.get_string("font_size").unwrap(), "small");

    // The next save should overwrite the temporary cleanly.
    let mut manager = manager;
    manager.set("font_size", "large").unwrap();
    manager.save().unwrap();
    assert!(!temporary_path.exists(), "next save must clean the tmp path via rename");
}

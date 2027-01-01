//! SQL Query Constants
//! This module centralizes all SQL queries used in the application.
//! Some queries may be reserved for future use or referenced in documentation.
#![allow(dead_code)]

// ============================================================================
// Embedded SQL Files
// ============================================================================

// Both files are embedded at compile time. Reading them via
// std::fs::read_to_string with a CWD-relative path silently works under
// `cargo tauri dev` (CWD = project root) but crashes the installed .msi/.exe,
// because the installed app's CWD is the install directory and `res/sql/` is
// not shipped there.

/// The schema and seed data that `db.rs` runs at every startup.
pub const INIT_SQL: &str = include_str!("../res/sql/dbaccess.sql");

/// Default categories for a new user (`category.rs`); `:pUserID` is replaced
/// with the user's id before it runs.
pub const DEFAULT_CATEGORIES_SEED: &str = include_str!("../res/sql/default_categories_seed.sql");

// ============================================================================
// Authentication Service Queries
// ============================================================================

pub const AUTH_GET_USER_BY_NAME: &str = r#"
SELECT USER_ID, NAME, PAW, ROLE, ENTRY_DT, UPDATE_DT 
FROM USERS 
WHERE NAME = ?
"#;

pub const AUTH_GET_NEXT_USER_ID: &str = "SELECT COALESCE(MAX(USER_ID), 0) + 1 as next_id FROM USERS";

pub const AUTH_INSERT_USER: &str = r#"
INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT)
VALUES (?, ?, ?, ?, datetime('now'))
"#;

pub const AUTH_CHECK_TABLE_EXISTS: &str = r#"
SELECT name FROM sqlite_master 
WHERE type='table' AND name='USERS'
"#;

pub const AUTH_COUNT_USERS: &str = "SELECT COUNT(*) as count FROM USERS";

pub const AUTH_COUNT_USERS_BY_ROLE: &str = "SELECT COUNT(*) as count FROM USERS WHERE ROLE = ?";

// ============================================================================
// User Management Service Queries
// ============================================================================

pub const USER_LIST_USERS: &str = r#"
SELECT USER_ID, NAME, ROLE, ENTRY_DT, UPDATE_DT 
FROM USERS 
ORDER BY USER_ID
"#;

/// The name as it is now (the session keeps the name at login).
pub const USER_GET_NAME_BY_ID: &str = "SELECT NAME FROM USERS WHERE USER_ID = ?";

pub const USER_GET_BY_ID: &str = r#"
SELECT USER_ID, NAME, ROLE, ENTRY_DT, UPDATE_DT 
FROM USERS 
WHERE USER_ID = ?
"#;

pub const USER_CHECK_NAME_EXISTS: &str = "SELECT COUNT(*) as count FROM USERS WHERE NAME = ?";

pub const USER_GET_NEXT_ID: &str = "SELECT COALESCE(MAX(USER_ID), 0) + 1 as next_id FROM USERS";

pub const USER_INSERT: &str = r#"
INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT)
VALUES (?, ?, ?, ?, datetime('now'))
"#;

pub const USER_UPDATE_NAME: &str = r#"
UPDATE USERS 
SET NAME = ?, UPDATE_DT = datetime('now') 
WHERE USER_ID = ?
"#;

pub const USER_CHECK_NAME_EXISTS_EXCLUDING_ID: &str = r#"
SELECT COUNT(*) as count 
FROM USERS 
WHERE NAME = ? AND USER_ID != ?
"#;

pub const USER_UPDATE_PASSWORD: &str = r#"
UPDATE USERS 
SET PAW = ?, UPDATE_DT = datetime('now') 
WHERE USER_ID = ?
"#;

pub const USER_GET_PASSWORD_BY_ID: &str = "SELECT PAW FROM USERS WHERE USER_ID = ?";

pub const USER_DELETE: &str = "DELETE FROM USERS WHERE USER_ID = ?";

/// Delete one user's rows from the per-user category tables, leaf → root.
/// These tables have no FK to USERS, so a USERS delete does not cascade to
/// them; `delete_general_user` runs these explicitly (latent-audit M3).
/// Leaf-first order keeps every child's FK to its parent satisfied.
pub const USER_DELETE_CATEGORIES: [&str; 6] = [
    "DELETE FROM CATEGORY3_I18N WHERE USER_ID = ?",
    "DELETE FROM CATEGORY3 WHERE USER_ID = ?",
    "DELETE FROM CATEGORY2_I18N WHERE USER_ID = ?",
    "DELETE FROM CATEGORY2 WHERE USER_ID = ?",
    "DELETE FROM CATEGORY1_I18N WHERE USER_ID = ?",
    "DELETE FROM CATEGORY1 WHERE USER_ID = ?",
];

/// Startup cleanup: remove category rows whose user no longer exists, left
/// by user deletes before latent-audit M3 was fixed. USER_ID is assigned as
/// MAX + 1, so a later user could otherwise reuse the id and inherit them.
pub const ORPHAN_USER_CATEGORIES_DELETE: [&str; 6] = [
    "DELETE FROM CATEGORY3_I18N WHERE USER_ID NOT IN (SELECT USER_ID FROM USERS)",
    "DELETE FROM CATEGORY3 WHERE USER_ID NOT IN (SELECT USER_ID FROM USERS)",
    "DELETE FROM CATEGORY2_I18N WHERE USER_ID NOT IN (SELECT USER_ID FROM USERS)",
    "DELETE FROM CATEGORY2 WHERE USER_ID NOT IN (SELECT USER_ID FROM USERS)",
    "DELETE FROM CATEGORY1_I18N WHERE USER_ID NOT IN (SELECT USER_ID FROM USERS)",
    "DELETE FROM CATEGORY1 WHERE USER_ID NOT IN (SELECT USER_ID FROM USERS)",
];

pub const USER_GET_PERIOD_SETTINGS: &str = r#"
SELECT MONTH_PERIOD_START_DAY, YEAR_PERIOD_START_MONTH, YEAR_PERIOD_START_DAY,
       COALESCE(MONTH_PERIOD_HOLIDAY_SHIFT, 0)
FROM USERS WHERE USER_ID = ?
"#;

pub const USER_UPDATE_PERIOD_SETTINGS: &str = r#"
UPDATE USERS
SET MONTH_PERIOD_START_DAY = ?,
    YEAR_PERIOD_START_MONTH = ?,
    YEAR_PERIOD_START_DAY = ?,
    MONTH_PERIOD_HOLIDAY_SHIFT = ?,
    UPDATE_DT = datetime('now')
WHERE USER_ID = ?
"#;

// ============================================================================
// Key Store Service Queries (common database only)
// ============================================================================
//
// These tables live only in the common database, never in a user's
// encrypted database: they are what opens those databases. Each user's
// database key is stored twice, wrapped with the user's password and
// sealed with the administrator's public key. See `database_key.rs`.

pub const KEY_STORE_CREATE_USER_DATABASE_KEYS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS USER_DATABASE_KEYS (
    USER_ID INTEGER NOT NULL,
    PASSWORD_SALT TEXT NOT NULL,
    PASSWORD_WRAPPED_KEY TEXT NOT NULL,
    ADMIN_SEALED_KEY TEXT NOT NULL,
    PASSWORD_RESET_DT DATETIME,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID),
    FOREIGN KEY(USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE
)
"#;

/// One row at most (`ADMIN_KEY_ID = 1`): the administrator's key pair.
pub const KEY_STORE_CREATE_ADMIN_KEYS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS ADMIN_KEYS (
    ADMIN_KEY_ID INTEGER NOT NULL CHECK (ADMIN_KEY_ID = 1),
    USER_ID INTEGER NOT NULL,
    PUBLIC_KEY TEXT NOT NULL,
    PASSWORD_SALT TEXT NOT NULL,
    PASSWORD_WRAPPED_SECRET TEXT NOT NULL,
    RECOVERY_SALT TEXT NOT NULL,
    RECOVERY_WRAPPED_SECRET TEXT NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(ADMIN_KEY_ID),
    FOREIGN KEY(USER_ID) REFERENCES USERS(USER_ID)
)
"#;

/// A record of each time the administrator opened a user's sealed key to
/// set a new password. Names are copied so the record still reads after a
/// user is renamed or deleted; there is no foreign key for the same reason.
pub const KEY_STORE_CREATE_PASSWORD_RESET_LOG_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS PASSWORD_RESET_LOG (
    LOG_ID INTEGER NOT NULL,
    ADMIN_USER_ID INTEGER NOT NULL,
    ADMIN_NAME VARCHAR(128) NOT NULL,
    TARGET_USER_ID INTEGER NOT NULL,
    TARGET_NAME VARCHAR(128) NOT NULL,
    RESET_DT DATETIME NOT NULL,
    PRIMARY KEY(LOG_ID AUTOINCREMENT)
)
"#;

/// The reset record cannot be changed or deleted through the app.
pub const KEY_STORE_CREATE_PASSWORD_RESET_LOG_NO_UPDATE_TRIGGER: &str = r#"
CREATE TRIGGER IF NOT EXISTS PASSWORD_RESET_LOG_NO_UPDATE
BEFORE UPDATE ON PASSWORD_RESET_LOG
BEGIN
    SELECT RAISE(ABORT, 'PASSWORD_RESET_LOG is append-only');
END
"#;

pub const KEY_STORE_CREATE_PASSWORD_RESET_LOG_NO_DELETE_TRIGGER: &str = r#"
CREATE TRIGGER IF NOT EXISTS PASSWORD_RESET_LOG_NO_DELETE
BEFORE DELETE ON PASSWORD_RESET_LOG
BEGIN
    SELECT RAISE(ABORT, 'PASSWORD_RESET_LOG is append-only');
END
"#;

pub const KEY_STORE_CREATE_TABLES: [&str; 5] = [
    KEY_STORE_CREATE_USER_DATABASE_KEYS_TABLE,
    KEY_STORE_CREATE_ADMIN_KEYS_TABLE,
    KEY_STORE_CREATE_PASSWORD_RESET_LOG_TABLE,
    KEY_STORE_CREATE_PASSWORD_RESET_LOG_NO_UPDATE_TRIGGER,
    KEY_STORE_CREATE_PASSWORD_RESET_LOG_NO_DELETE_TRIGGER,
];

pub const KEY_STORE_INSERT_USER_DATABASE_KEY: &str = r#"
INSERT INTO USER_DATABASE_KEYS
    (USER_ID, PASSWORD_SALT, PASSWORD_WRAPPED_KEY, ADMIN_SEALED_KEY, ENTRY_DT)
VALUES (?, ?, ?, ?, datetime('now'))
"#;

pub const KEY_STORE_GET_USER_DATABASE_KEY: &str = r#"
SELECT USER_ID, PASSWORD_SALT, PASSWORD_WRAPPED_KEY, ADMIN_SEALED_KEY, PASSWORD_RESET_DT
FROM USER_DATABASE_KEYS
WHERE USER_ID = ?
"#;

/// New password wrap after the user changed their own password. Clears a
/// pending reset notice: the user has chosen a password of their own.
pub const KEY_STORE_UPDATE_USER_PASSWORD_WRAP: &str = r#"
UPDATE USER_DATABASE_KEYS
SET PASSWORD_SALT = ?, PASSWORD_WRAPPED_KEY = ?, PASSWORD_RESET_DT = NULL,
    UPDATE_DT = datetime('now')
WHERE USER_ID = ?
"#;

/// New password wrap set by the administrator, with the time of the reset
/// so the user is told at their next login.
pub const KEY_STORE_RESET_USER_PASSWORD_WRAP: &str = r#"
UPDATE USER_DATABASE_KEYS
SET PASSWORD_SALT = ?, PASSWORD_WRAPPED_KEY = ?, PASSWORD_RESET_DT = ?,
    UPDATE_DT = datetime('now')
WHERE USER_ID = ?
"#;

pub const KEY_STORE_COUNT_USERS_WITHOUT_DATABASE_KEY: &str = r#"
SELECT COUNT(*)
FROM USERS u
LEFT JOIN USER_DATABASE_KEYS k ON k.USER_ID = u.USER_ID
WHERE k.USER_ID IS NULL
"#;

pub const KEY_STORE_INSERT_ADMIN_KEYS: &str = r#"
INSERT INTO ADMIN_KEYS
    (ADMIN_KEY_ID, USER_ID, PUBLIC_KEY, PASSWORD_SALT, PASSWORD_WRAPPED_SECRET,
     RECOVERY_SALT, RECOVERY_WRAPPED_SECRET, ENTRY_DT)
VALUES (1, ?, ?, ?, ?, ?, ?, datetime('now'))
"#;

pub const KEY_STORE_GET_ADMIN_KEYS: &str = r#"
SELECT USER_ID, PUBLIC_KEY, PASSWORD_SALT, PASSWORD_WRAPPED_SECRET,
       RECOVERY_SALT, RECOVERY_WRAPPED_SECRET
FROM ADMIN_KEYS
WHERE ADMIN_KEY_ID = 1
"#;

pub const KEY_STORE_UPDATE_ADMIN_PASSWORD_WRAP: &str = r#"
UPDATE ADMIN_KEYS
SET PASSWORD_SALT = ?, PASSWORD_WRAPPED_SECRET = ?, UPDATE_DT = datetime('now')
WHERE ADMIN_KEY_ID = 1
"#;

pub const KEY_STORE_INSERT_PASSWORD_RESET_LOG: &str = r#"
INSERT INTO PASSWORD_RESET_LOG
    (ADMIN_USER_ID, ADMIN_NAME, TARGET_USER_ID, TARGET_NAME, RESET_DT)
VALUES (?, ?, ?, ?, ?)
"#;

pub const KEY_STORE_LIST_PASSWORD_RESET_LOG: &str = r#"
SELECT LOG_ID, ADMIN_USER_ID, ADMIN_NAME, TARGET_USER_ID, TARGET_NAME, RESET_DT
FROM PASSWORD_RESET_LOG
ORDER BY LOG_ID DESC
"#;

// ============================================================================
// Legacy Database Queries (moving data out of the single database file of
// versions before per-user encryption)
// ============================================================================

/// Whether the users of an older database were imported and their rows are
/// still being moved (IS_DONE = 0). Only then may the older file be
/// deleted: a file put back under the old name after the move finished
/// (an old backup, say) is left alone.
pub const LEGACY_CREATE_MIGRATION_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS LEGACY_MIGRATION (
    MIGRATION_ID INTEGER PRIMARY KEY CHECK (MIGRATION_ID = 1),
    IS_DONE INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME DEFAULT CURRENT_TIMESTAMP,
    UPDATE_DT DATETIME
)
"#;

pub const LEGACY_START_MIGRATION: &str =
    "INSERT OR REPLACE INTO LEGACY_MIGRATION (MIGRATION_ID, IS_DONE) VALUES (1, 0)";

pub const LEGACY_COUNT_PENDING_MIGRATION: &str = "SELECT COUNT(*) FROM LEGACY_MIGRATION WHERE IS_DONE = 0";

pub const LEGACY_FINISH_MIGRATION: &str =
    "UPDATE LEGACY_MIGRATION SET IS_DONE = 1, UPDATE_DT = datetime('now')";

/// The database of older versions is attached under this schema name.
pub const LEGACY_ATTACH: &str = "ATTACH DATABASE ? AS legacy";

/// Attach the unencrypted older database to a user's encrypted one. The
/// empty key says the attached file is not encrypted.
pub const LEGACY_ATTACH_UNENCRYPTED: &str = "ATTACH DATABASE ? AS legacy KEY ''";

pub const LEGACY_DETACH: &str = "DETACH DATABASE legacy";

pub const LEGACY_COUNT_USERS: &str = "SELECT COUNT(*) FROM legacy.USERS";

/// USERS columns of the common database, in table order. Both files have
/// the same columns once migrated, but not always in the same order
/// (ALTER TABLE adds a column at the end), so they are copied by name.
pub const LEGACY_GET_USERS_COLUMNS: &str = "SELECT name FROM pragma_table_info('USERS') ORDER BY cid";

/// `{columns}` is replaced with the quoted column list from
/// `LEGACY_GET_USERS_COLUMNS`, names read from the schema itself.
pub const LEGACY_COPY_USERS_TEMPLATE: &str =
    "INSERT INTO USERS ({columns}) SELECT {columns} FROM legacy.USERS";

/// Copy every table and row of the attached older database into the
/// (empty) encrypted one.
pub const LEGACY_EXPORT_INTO_MAIN: &str = "SELECT sqlcipher_export('main', 'legacy')";

/// After the copy, drop every other user. Their rows in the tables with an
/// FK to USERS go with the cascade; the category tables have none and are
/// emptied by `LEGACY_DELETE_OTHER_USERS_CATEGORIES`.
pub const LEGACY_DELETE_OTHER_USERS: &str = "DELETE FROM USERS WHERE USER_ID <> ?";

/// Leaf → root, like `USER_DELETE_CATEGORIES`.
pub const LEGACY_DELETE_OTHER_USERS_CATEGORIES: [&str; 6] = [
    "DELETE FROM CATEGORY3_I18N WHERE USER_ID <> ?",
    "DELETE FROM CATEGORY3 WHERE USER_ID <> ?",
    "DELETE FROM CATEGORY2_I18N WHERE USER_ID <> ?",
    "DELETE FROM CATEGORY2 WHERE USER_ID <> ?",
    "DELETE FROM CATEGORY1_I18N WHERE USER_ID <> ?",
    "DELETE FROM CATEGORY1 WHERE USER_ID <> ?",
];

/// Rewrite the file without the free pages the deletes left, so no other
/// user's rows stay readable inside it.
pub const LEGACY_VACUUM: &str = "VACUUM";

// ============================================================================
// I18N Service Queries
// ============================================================================

pub const I18N_GET_RESOURCE: &str = r#"
SELECT RESOURCE_VALUE 
FROM I18N_RESOURCES 
WHERE RESOURCE_KEY = ? AND LANG_CODE = ?
"#;

pub const I18N_GET_BY_CATEGORY: &str = r#"
SELECT RESOURCE_KEY, RESOURCE_VALUE 
FROM I18N_RESOURCES 
WHERE LANG_CODE = ? AND CATEGORY = ?
"#;

pub const I18N_GET_ALL: &str = r#"
SELECT RESOURCE_KEY, RESOURCE_VALUE 
FROM I18N_RESOURCES 
WHERE LANG_CODE = ?
"#;

/// How an i18n seed statement in res/sql/dbaccess.sql starts.
pub const I18N_SEED_INSERT_PREFIX: &str = "INSERT OR IGNORE INTO I18N_RESOURCES";

/// What `Database::initialize` runs in place of `I18N_SEED_INSERT_PREFIX`.
pub const I18N_SEED_UPSERT_PREFIX: &str = "INSERT INTO I18N_RESOURCES";

/// Appended to every i18n seed statement (latent-audit L33). INSERT OR IGNORE
/// never changed a row that was already there, so a wording fixed in
/// dbaccess.sql did not reach an existing database. Now:
/// - the same key and language: the wording is brought up to date (only when
///   it differs, so a normal startup writes nothing);
/// - only the RESOURCE_ID is taken by another key: skipped, as before, so a
///   different key's row is never overwritten.
pub const I18N_SEED_UPSERT_SUFFIX: &str = r#"
ON CONFLICT(RESOURCE_KEY, LANG_CODE) DO UPDATE SET
    RESOURCE_VALUE = excluded.RESOURCE_VALUE,
    UPDATE_DT = datetime('now')
WHERE RESOURCE_VALUE IS NOT excluded.RESOURCE_VALUE
ON CONFLICT DO NOTHING
"#;

pub const I18N_GET_AVAILABLE_LANGUAGES: &str = r#"
SELECT DISTINCT LANG_CODE 
FROM I18N_RESOURCES 
ORDER BY LANG_CODE
"#;

// ============================================================================
// Category Service Queries
// ============================================================================

// PR4 (Fable-5 #24): category.rs count queries used for either a
// "already populated?" guard or as the incremental suffix for the next
// CATEGORY{2,3}_CODE (`C2_{USER}_{CATEGORY1}_{count+1}`).
pub const CATEGORY2_COUNT_BY_USER: &str = "SELECT COUNT(*) FROM CATEGORY2 WHERE USER_ID = ?";

pub const CATEGORY2_COUNT_BY_USER_AND_CATEGORY1: &str =
    "SELECT COUNT(*) FROM CATEGORY2 WHERE USER_ID = ? AND CATEGORY1_CODE = ?";

pub const CATEGORY3_COUNT_BY_USER_AND_CATEGORY2: &str =
    "SELECT COUNT(*) FROM CATEGORY3 WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ?";

pub const CATEGORY1_LIST: &str = r#"
SELECT 
    c.USER_ID,
    c.CATEGORY1_CODE,
    c.DISPLAY_ORDER,
    COALESCE(i18n.CATEGORY1_NAME_I18N, c.CATEGORY1_NAME) as CATEGORY1_NAME,
    c.IS_DISABLED
FROM CATEGORY1 c
LEFT JOIN CATEGORY1_I18N i18n 
    ON c.USER_ID = i18n.USER_ID 
    AND c.CATEGORY1_CODE = i18n.CATEGORY1_CODE 
    AND i18n.LANG_CODE = ?
WHERE c.USER_ID = ? AND c.IS_DISABLED = 0
ORDER BY c.DISPLAY_ORDER
"#;

pub const CATEGORY1_TREE: &str = r#"
SELECT 
    c.CATEGORY1_CODE,
    c.DISPLAY_ORDER,
    COALESCE(i18n.CATEGORY1_NAME_I18N, c.CATEGORY1_NAME) as name
FROM CATEGORY1 c
LEFT JOIN CATEGORY1_I18N i18n 
    ON c.USER_ID = i18n.USER_ID 
    AND c.CATEGORY1_CODE = i18n.CATEGORY1_CODE 
    AND i18n.LANG_CODE = ?
WHERE c.USER_ID = ? AND c.IS_DISABLED = 0
ORDER BY c.DISPLAY_ORDER
"#;

// PR11 (Fable-5 #31): the CATEGORY{2,3}_TREE queries used to be
// invoked once per parent row inside a nested loop
// (`get_category_tree` / `get_category_tree_all`), giving a
// 1 + N + N×M query pattern. They are now issued once each and
// grouped in Rust — the parent code columns are included in the
// SELECT so the caller can bucket rows by parent, and the WHERE
// no longer filters on the parent code. Bind order is (lang_code,
// user_id).
pub const CATEGORY2_TREE: &str = r#"
SELECT
    c.CATEGORY1_CODE,
    c.CATEGORY2_CODE,
    c.DISPLAY_ORDER,
    COALESCE(i18n.CATEGORY2_NAME_I18N, c.CATEGORY2_NAME) as name
FROM CATEGORY2 c
LEFT JOIN CATEGORY2_I18N i18n
    ON c.USER_ID = i18n.USER_ID
    AND c.CATEGORY1_CODE = i18n.CATEGORY1_CODE
    AND c.CATEGORY2_CODE = i18n.CATEGORY2_CODE
    AND i18n.LANG_CODE = ?
WHERE c.USER_ID = ? AND c.IS_DISABLED = 0
ORDER BY c.CATEGORY1_CODE, c.DISPLAY_ORDER
"#;

pub const CATEGORY3_TREE: &str = r#"
SELECT
    c.CATEGORY1_CODE,
    c.CATEGORY2_CODE,
    c.CATEGORY3_CODE,
    c.DISPLAY_ORDER,
    COALESCE(i18n.CATEGORY3_NAME_I18N, c.CATEGORY3_NAME) as name
FROM CATEGORY3 c
LEFT JOIN CATEGORY3_I18N i18n
    ON c.USER_ID = i18n.USER_ID
    AND c.CATEGORY1_CODE = i18n.CATEGORY1_CODE
    AND c.CATEGORY2_CODE = i18n.CATEGORY2_CODE
    AND c.CATEGORY3_CODE = i18n.CATEGORY3_CODE
    AND i18n.LANG_CODE = ?
WHERE c.USER_ID = ?
    AND c.IS_DISABLED = 0
ORDER BY c.CATEGORY1_CODE, c.CATEGORY2_CODE, c.DISPLAY_ORDER
"#;

// Category tree queries including disabled items (for management screen)
// Same PR11 flat shape as CATEGORY{2,3}_TREE above.
pub const CATEGORY2_TREE_ALL: &str = r#"
SELECT
    c.CATEGORY1_CODE,
    c.CATEGORY2_CODE,
    c.DISPLAY_ORDER,
    c.IS_DISABLED,
    COALESCE(i18n.CATEGORY2_NAME_I18N, c.CATEGORY2_NAME) as name
FROM CATEGORY2 c
LEFT JOIN CATEGORY2_I18N i18n
    ON c.USER_ID = i18n.USER_ID
    AND c.CATEGORY1_CODE = i18n.CATEGORY1_CODE
    AND c.CATEGORY2_CODE = i18n.CATEGORY2_CODE
    AND i18n.LANG_CODE = ?
WHERE c.USER_ID = ?
ORDER BY c.CATEGORY1_CODE, c.IS_DISABLED, c.DISPLAY_ORDER
"#;

pub const CATEGORY3_TREE_ALL: &str = r#"
SELECT
    c.CATEGORY1_CODE,
    c.CATEGORY2_CODE,
    c.CATEGORY3_CODE,
    c.DISPLAY_ORDER,
    c.IS_DISABLED,
    COALESCE(i18n.CATEGORY3_NAME_I18N, c.CATEGORY3_NAME) as name
FROM CATEGORY3 c
LEFT JOIN CATEGORY3_I18N i18n
    ON c.USER_ID = i18n.USER_ID
    AND c.CATEGORY1_CODE = i18n.CATEGORY1_CODE
    AND c.CATEGORY2_CODE = i18n.CATEGORY2_CODE
    AND c.CATEGORY3_CODE = i18n.CATEGORY3_CODE
    AND i18n.LANG_CODE = ?
WHERE c.USER_ID = ?
ORDER BY c.CATEGORY1_CODE, c.CATEGORY2_CODE, c.IS_DISABLED, c.DISPLAY_ORDER
"#;

/// Only matches a currently *disabled* CATEGORY2, so `rows_affected() == 1`
/// means "hidden → shown" — the only case in which its CATEGORY3 children
/// are re-enabled too (CodeRabbit on #146). Zero rows means already enabled
/// or missing; check with CATEGORY2_GET_ORDER to tell them apart.
pub const CATEGORY2_ENABLE: &str = r#"
UPDATE CATEGORY2
SET IS_DISABLED = 0, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND IS_DISABLED = 1
"#;

/// Re-enable every CATEGORY3 under a CATEGORY2 — the counterpart of
/// CATEGORY3_DISABLE_BY_CATEGORY2, run when the CATEGORY2 is shown again
/// (latent-audit M8).
pub const CATEGORY3_ENABLE_BY_CATEGORY2: &str = r#"
UPDATE CATEGORY3
SET IS_DISABLED = 0, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND IS_DISABLED = 1
"#;

pub const CATEGORY3_ENABLE: &str = r#"
UPDATE CATEGORY3
SET IS_DISABLED = 0, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND CATEGORY3_CODE = ?
"#;

pub const CATEGORY2_GET_MAX_ORDER: &str = r#"
SELECT COALESCE(MAX(DISPLAY_ORDER), 0) as max_order
FROM CATEGORY2
WHERE USER_ID = ? AND CATEGORY1_CODE = ?
"#;

pub const CATEGORY2_INSERT: &str = r#"
INSERT INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER, CATEGORY2_NAME, IS_DISABLED, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, 0, datetime('now'))
"#;

pub const CATEGORY2_I18N_INSERT: &str = r#"
INSERT INTO CATEGORY2_I18N (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, LANG_CODE, CATEGORY2_NAME_I18N, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, datetime('now'))
"#;

pub const CATEGORY3_GET_MAX_ORDER: &str = r#"
SELECT COALESCE(MAX(DISPLAY_ORDER), 0) as max_order
FROM CATEGORY3
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ?
"#;

pub const CATEGORY3_INSERT: &str = r#"
INSERT INTO CATEGORY3 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, DISPLAY_ORDER, CATEGORY3_NAME, IS_DISABLED, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, ?, 0, datetime('now'))
"#;

pub const CATEGORY3_I18N_INSERT: &str = r#"
INSERT INTO CATEGORY3_I18N (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, LANG_CODE, CATEGORY3_NAME_I18N, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, ?, datetime('now'))
"#;

pub const CATEGORY2_CHECK_DUPLICATE_NAME: &str = r#"
SELECT COUNT(*) as count FROM CATEGORY2_I18N 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_NAME_I18N = ? AND LANG_CODE = ?
"#;

pub const CATEGORY2_CHECK_DUPLICATE_NAME_EXCLUDING: &str = r#"
SELECT COUNT(*) as count FROM CATEGORY2_I18N 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE != ? 
AND LANG_CODE = ? AND CATEGORY2_NAME_I18N = ?
"#;

pub const CATEGORY3_CHECK_DUPLICATE_NAME: &str = r#"
SELECT COUNT(*) as count FROM CATEGORY3_I18N 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND CATEGORY3_NAME_I18N = ? AND LANG_CODE = ?
"#;

pub const CATEGORY3_CHECK_DUPLICATE_NAME_EXCLUDING: &str = r#"
SELECT COUNT(*) as count FROM CATEGORY3_I18N 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? 
AND CATEGORY3_CODE != ? AND LANG_CODE = ? AND CATEGORY3_NAME_I18N = ?
"#;

pub const CATEGORY2_I18N_UPDATE: &str = r#"
UPDATE CATEGORY2_I18N 
SET CATEGORY2_NAME_I18N = ?, UPDATE_DT = datetime('now') 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND LANG_CODE = ?
"#;

pub const CATEGORY3_I18N_UPDATE: &str = r#"
UPDATE CATEGORY3_I18N 
SET CATEGORY3_NAME_I18N = ?, UPDATE_DT = datetime('now') 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND CATEGORY3_CODE = ? AND LANG_CODE = ?
"#;

pub const CATEGORY2_GET_FOR_EDIT: &str = r#"
SELECT 
    c.CATEGORY2_CODE,
    c.CATEGORY2_NAME,
    COALESCE(i18n_ja.CATEGORY2_NAME_I18N, c.CATEGORY2_NAME) as name_ja,
    COALESCE(i18n_en.CATEGORY2_NAME_I18N, c.CATEGORY2_NAME) as name_en
FROM CATEGORY2 c
LEFT JOIN CATEGORY2_I18N i18n_ja 
    ON c.USER_ID = i18n_ja.USER_ID 
    AND c.CATEGORY1_CODE = i18n_ja.CATEGORY1_CODE 
    AND c.CATEGORY2_CODE = i18n_ja.CATEGORY2_CODE 
    AND i18n_ja.LANG_CODE = 'ja'
LEFT JOIN CATEGORY2_I18N i18n_en 
    ON c.USER_ID = i18n_en.USER_ID 
    AND c.CATEGORY1_CODE = i18n_en.CATEGORY1_CODE 
    AND c.CATEGORY2_CODE = i18n_en.CATEGORY2_CODE 
    AND i18n_en.LANG_CODE = 'en'
WHERE c.USER_ID = ? AND c.CATEGORY1_CODE = ? AND c.CATEGORY2_CODE = ?
"#;

pub const CATEGORY3_GET_FOR_EDIT: &str = r#"
SELECT 
    c.CATEGORY3_CODE,
    c.CATEGORY3_NAME,
    COALESCE(i18n_ja.CATEGORY3_NAME_I18N, c.CATEGORY3_NAME) as name_ja,
    COALESCE(i18n_en.CATEGORY3_NAME_I18N, c.CATEGORY3_NAME) as name_en
FROM CATEGORY3 c
LEFT JOIN CATEGORY3_I18N i18n_ja 
    ON c.USER_ID = i18n_ja.USER_ID 
    AND c.CATEGORY1_CODE = i18n_ja.CATEGORY1_CODE 
    AND c.CATEGORY2_CODE = i18n_ja.CATEGORY2_CODE 
    AND c.CATEGORY3_CODE = i18n_ja.CATEGORY3_CODE 
    AND i18n_ja.LANG_CODE = 'ja'
LEFT JOIN CATEGORY3_I18N i18n_en 
    ON c.USER_ID = i18n_en.USER_ID 
    AND c.CATEGORY1_CODE = i18n_en.CATEGORY1_CODE 
    AND c.CATEGORY2_CODE = i18n_en.CATEGORY2_CODE 
    AND c.CATEGORY3_CODE = i18n_en.CATEGORY3_CODE 
    AND i18n_en.LANG_CODE = 'en'
WHERE c.USER_ID = ? AND c.CATEGORY1_CODE = ? AND c.CATEGORY2_CODE = ? AND c.CATEGORY3_CODE = ?
"#;

// ============================================================================
// Category Order Management Queries
// ============================================================================

/// Does the user have this CATEGORY1? Checked before generating a child
/// code from it (latent-audit L20). Binds: (user_id, category1_code).
pub const CATEGORY1_EXISTS: &str = r#"
SELECT 1 FROM CATEGORY1 WHERE USER_ID = ? AND CATEGORY1_CODE = ? LIMIT 1
"#;

/// Is this CATEGORY3 code already used anywhere in the user's tree, under
/// any parent? Generated codes must be unique per user because the
/// transaction search filters on the CATEGORY3 code alone (latent-audit L20).
/// Binds: (user_id, category3_code).
pub const CATEGORY3_CODE_EXISTS_FOR_USER: &str = r#"
SELECT 1 FROM CATEGORY3 WHERE USER_ID = ? AND CATEGORY3_CODE = ? LIMIT 1
"#;

pub const CATEGORY2_GET_ORDER: &str = r#"
SELECT DISPLAY_ORDER FROM CATEGORY2 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ?
"#;

pub const CATEGORY2_UPDATE_ORDER: &str = r#"
UPDATE CATEGORY2 SET DISPLAY_ORDER = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ?
"#;

/// The nearest visible sibling before / after a CATEGORY2, which "↑" / "↓"
/// swaps with. Hidden siblings are skipped: swapping with one changes
/// nothing on screen (scan2-M5). Binds: (user_id, category1_code, order).
/// Returns (CATEGORY2_CODE, DISPLAY_ORDER).
pub const CATEGORY2_GET_PREV_VISIBLE_SIBLING: &str = r#"
SELECT CATEGORY2_CODE, DISPLAY_ORDER FROM CATEGORY2
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND IS_DISABLED = 0 AND DISPLAY_ORDER < ?
ORDER BY DISPLAY_ORDER DESC LIMIT 1
"#;

pub const CATEGORY2_GET_NEXT_VISIBLE_SIBLING: &str = r#"
SELECT CATEGORY2_CODE, DISPLAY_ORDER FROM CATEGORY2
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND IS_DISABLED = 0 AND DISPLAY_ORDER > ?
ORDER BY DISPLAY_ORDER ASC LIMIT 1
"#;

pub const CATEGORY3_GET_ORDER: &str = r#"
SELECT DISPLAY_ORDER FROM CATEGORY3 
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND CATEGORY3_CODE = ?
"#;

pub const CATEGORY3_UPDATE_ORDER: &str = r#"
UPDATE CATEGORY3 SET DISPLAY_ORDER = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND CATEGORY3_CODE = ?
"#;

/// The nearest visible sibling before / after a CATEGORY3 (see
/// CATEGORY2_GET_PREV_VISIBLE_SIBLING). Binds: (user_id, category1_code,
/// category2_code, order). Returns (CATEGORY3_CODE, DISPLAY_ORDER).
pub const CATEGORY3_GET_PREV_VISIBLE_SIBLING: &str = r#"
SELECT CATEGORY3_CODE, DISPLAY_ORDER FROM CATEGORY3
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND IS_DISABLED = 0 AND DISPLAY_ORDER < ?
ORDER BY DISPLAY_ORDER DESC LIMIT 1
"#;

pub const CATEGORY3_GET_NEXT_VISIBLE_SIBLING: &str = r#"
SELECT CATEGORY3_CODE, DISPLAY_ORDER FROM CATEGORY3
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND IS_DISABLED = 0 AND DISPLAY_ORDER > ?
ORDER BY DISPLAY_ORDER ASC LIMIT 1
"#;

pub const CATEGORY2_DELETE_LOGICAL: &str = r#"
UPDATE CATEGORY2
SET IS_DISABLED = 1, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ?
"#;

pub const CATEGORY3_DELETE_LOGICAL: &str = r#"
UPDATE CATEGORY3
SET IS_DISABLED = 1, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND CATEGORY3_CODE = ?
"#;

pub const CATEGORY3_DISABLE_BY_CATEGORY2: &str = r#"
UPDATE CATEGORY3
SET IS_DISABLED = 1, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ? AND IS_DISABLED = 0
"#;

// ============================================================================
// Account Management Service Queries
// ============================================================================

// Note: get_accounts() and get_account_by_code() use sqlx::query_as! macro
// with hardcoded SQL for compile-time type checking. The queries below are
// provided for reference but not used directly in those functions.

// Account Templates
pub const ACCOUNT_TEMPLATE_LIST: &str = r#"
SELECT TEMPLATE_ID, TEMPLATE_CODE, TEMPLATE_NAME_JA, TEMPLATE_NAME_EN, DISPLAY_ORDER, ENTRY_DT
FROM ACCOUNT_TEMPLATES
ORDER BY DISPLAY_ORDER
"#;

// User Accounts
pub const ACCOUNT_LIST_BY_USER: &str = r#"
SELECT ACCOUNT_ID, USER_ID, ACCOUNT_CODE, ACCOUNT_NAME, TEMPLATE_CODE, 
       INITIAL_BALANCE, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM ACCOUNTS
WHERE USER_ID = ? AND IS_DISABLED = 0
ORDER BY DISPLAY_ORDER, ACCOUNT_CODE
"#;

pub const ACCOUNT_LIST_BY_USER_INCLUDING_DISABLED: &str = r#"
SELECT ACCOUNT_ID, USER_ID, ACCOUNT_CODE, ACCOUNT_NAME, TEMPLATE_CODE,
       INITIAL_BALANCE, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM ACCOUNTS
WHERE USER_ID = ?
ORDER BY DISPLAY_ORDER, ACCOUNT_CODE
"#;

pub const ACCOUNT_GET_BY_CODE: &str = r#"
SELECT ACCOUNT_ID, USER_ID, ACCOUNT_CODE, ACCOUNT_NAME, TEMPLATE_CODE, 
       INITIAL_BALANCE, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM ACCOUNTS
WHERE USER_ID = ? AND ACCOUNT_CODE = ?
"#;

pub const ACCOUNT_CHECK_DUPLICATE_CODE: &str = r#"
SELECT COUNT(*) as count
FROM ACCOUNTS
WHERE USER_ID = ? AND ACCOUNT_CODE = ? AND IS_DISABLED = 0
"#;

/// Adds an account, or reuses the row of a disabled account with the same
/// code (UNIQUE(USER_ID, ACCOUNT_CODE) covers disabled rows too), taking
/// the new name, template, balance and disabled flag.
/// Binds: (user_id, code, name, template, initial_balance, display_order,
/// is_disabled).
pub const ACCOUNT_UPSERT: &str = r#"
INSERT INTO ACCOUNTS (USER_ID, ACCOUNT_CODE, ACCOUNT_NAME, TEMPLATE_CODE, 
                      INITIAL_BALANCE, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, ?, ?, datetime('now'))
ON CONFLICT(USER_ID, ACCOUNT_CODE) 
DO UPDATE SET 
    ACCOUNT_NAME = excluded.ACCOUNT_NAME,
    TEMPLATE_CODE = excluded.TEMPLATE_CODE,
    INITIAL_BALANCE = excluded.INITIAL_BALANCE,
    DISPLAY_ORDER = excluded.DISPLAY_ORDER,
    IS_DISABLED = excluded.IS_DISABLED,
    UPDATE_DT = datetime('now')
"#;

pub const ACCOUNT_UPDATE: &str = r#"
UPDATE ACCOUNTS 
SET ACCOUNT_NAME = ?, TEMPLATE_CODE = ?, INITIAL_BALANCE = ?, 
    DISPLAY_ORDER = ?, IS_DISABLED = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND ACCOUNT_CODE = ?
"#;

/// Physical delete; only run after ACCOUNT_CHECK_IN_USE finds no reference
/// (latent-audit M7).
pub const ACCOUNT_DELETE: &str = r#"
DELETE FROM ACCOUNTS
WHERE USER_ID = ? AND ACCOUNT_CODE = ?
"#;

/// Delete-lock guard: does any transaction or recurring rule still name
/// this account on either side (FROM_ACCOUNT_CODE / TO_ACCOUNT_CODE)?
/// Deleted (IS_DISABLED=1) transactions also count as a reference — they
/// remain in history and their account handle must not be recycled.
/// Binds: (user_id, account_code, account_code, user_id, account_code,
/// account_code).
pub const ACCOUNT_CHECK_IN_USE: &str = r#"
SELECT EXISTS(
    SELECT 1 FROM TRANSACTIONS_HEADER
    WHERE USER_ID = ?
      AND (FROM_ACCOUNT_CODE = ? OR TO_ACCOUNT_CODE = ?)
    UNION ALL
    SELECT 1 FROM RECURRING_RULES
    WHERE USER_ID = ?
      AND (FROM_ACCOUNT_CODE = ? OR TO_ACCOUNT_CODE = ?)
)
"#;

pub const ACCOUNT_GET_NEXT_DISPLAY_ORDER: &str = r#"
SELECT COALESCE(MAX(DISPLAY_ORDER), 0) + 1 as next_order
FROM ACCOUNTS
WHERE USER_ID = ?
"#;

// PR4: extracted from account.rs to satisfy the "all queries live in
// sql_queries.rs" project rule (Fable-5 #24).
// PR4 (Fable-5 #24): holiday.rs inline SQL moved out.
pub const HOLIDAY_GET_USER_LOCALE: &str = r#"
SELECT COALESCE(HOLIDAY_LOCALE, 'JP') FROM USERS WHERE USER_ID = ?
"#;

pub const HOLIDAY_LIST_STANDARD_IN_RANGE: &str = r#"
SELECT HOLIDAY_DATE FROM HOLIDAYS_STANDARD
WHERE LOCALE = ? AND HOLIDAY_DATE BETWEEN ? AND ?
"#;

pub const HOLIDAY_LIST_USER_CUSTOM_IN_RANGE: &str = r#"
SELECT HOLIDAY_DATE FROM HOLIDAYS_USER_CUSTOM
WHERE USER_ID = ? AND HOLIDAY_DATE BETWEEN ? AND ?
"#;

pub const ACCOUNT_TEMPLATE_GET_NONE: &str = r#"
SELECT TEMPLATE_ID, TEMPLATE_CODE, TEMPLATE_NAME_JA, TEMPLATE_NAME_EN, DISPLAY_ORDER, ENTRY_DT
FROM ACCOUNT_TEMPLATES
WHERE TEMPLATE_CODE = 'NONE'
"#;

/// Running balance of every active account for `user_id` (plus disabled
/// ones whose balance is not zero), counted up to and
/// including `?` (as_of_date, `YYYY-MM-DD`). Applies actualised
/// transactions only (`IS_SCHEDULED = 0`):
///   + INCOME  with TO_ACCOUNT   = a.ACCOUNT_CODE
///   - EXPENSE with FROM_ACCOUNT = a.ACCOUNT_CODE
///   + TRANSFER with TO_ACCOUNT  = a.ACCOUNT_CODE
///   - TRANSFER with FROM_ACCOUNT = a.ACCOUNT_CODE
///
/// The single-pass CASE keeps a transfer visible to both source and
/// destination accounts with sign flipped per side. Bindings: (as_of_date,
/// user_id).
pub const ACCOUNT_BALANCES_AS_OF: &str = r#"
SELECT
    a.ACCOUNT_CODE,
    a.ACCOUNT_NAME,
    a.INITIAL_BALANCE
        -- Fable-5 review #20 — sum every applicable arm independently
        -- instead of using a single CASE that stops at first match.
        -- The old shape put the TRANSFER-TO arm ahead of the
        -- TRANSFER-FROM arm, so a self-transfer (from == to == a)
        -- matched only the credit side and inflated the balance by the
        -- transfer amount. Four independent CASE expressions each
        -- resolve to 0 when their condition doesn't fire, so the sum
        -- nets to zero for a self-transfer even if a stale one is
        -- already in the DB; the write-side guards in
        -- `save_transaction_header` / `update_transaction_header`
        -- prevent new occurrences.
        + COALESCE(SUM(
              CASE WHEN th.CATEGORY1_CODE = 'INCOME'
                        AND th.TO_ACCOUNT_CODE = a.ACCOUNT_CODE
                   THEN th.TOTAL_AMOUNT ELSE 0 END
            + CASE WHEN th.CATEGORY1_CODE = 'EXPENSE'
                        AND th.FROM_ACCOUNT_CODE = a.ACCOUNT_CODE
                   THEN -th.TOTAL_AMOUNT ELSE 0 END
            + CASE WHEN th.CATEGORY1_CODE = 'TRANSFER'
                        AND th.TO_ACCOUNT_CODE = a.ACCOUNT_CODE
                   THEN th.TOTAL_AMOUNT ELSE 0 END
            + CASE WHEN th.CATEGORY1_CODE = 'TRANSFER'
                        AND th.FROM_ACCOUNT_CODE = a.ACCOUNT_CODE
                   THEN -th.TOTAL_AMOUNT ELSE 0 END
        ), 0) AS BALANCE,
    a.DISPLAY_ORDER,
    a.IS_DISABLED
FROM ACCOUNTS a
LEFT JOIN TRANSACTIONS_HEADER th
    ON th.USER_ID = a.USER_ID
   AND th.IS_SCHEDULED = 0
   AND DATE(th.TRANSACTION_DATE) <= DATE(?)
   AND ( th.FROM_ACCOUNT_CODE = a.ACCOUNT_CODE
      OR th.TO_ACCOUNT_CODE   = a.ACCOUNT_CODE )
WHERE a.USER_ID = ?
GROUP BY a.ACCOUNT_CODE, a.ACCOUNT_NAME, a.INITIAL_BALANCE, a.DISPLAY_ORDER, a.IS_DISABLED
-- A disabled account that still holds money stays listed, so its balance
-- does not silently drop out of the dashboard (latent-audit M7).
HAVING a.IS_DISABLED = 0 OR BALANCE <> 0
ORDER BY a.DISPLAY_ORDER
"#;

// ============================================================================
// Database Service Queries
// ============================================================================

pub const DB_PRAGMA_WAL: &str = "PRAGMA journal_mode = WAL;";

pub const DB_TEST_CONNECTION: &str = "SELECT 1 as test";

// ============================================================================
// Test-Only Queries (用于测试代码)
// ============================================================================

#[cfg(test)]
pub const TEST_COUNT_CATEGORY1_BY_USER: &str = "SELECT COUNT(*) FROM CATEGORY1 WHERE USER_ID = ?";

pub const TEST_COUNT_SHOPS_BY_USER: &str = "SELECT COUNT(*) FROM SHOPS WHERE USER_ID = ?";

pub const TEST_LIST_TABLES_WITH_USER_ID: &str = r#"
SELECT m.name AS name
FROM sqlite_master m
WHERE m.type = 'table'
  AND EXISTS (SELECT 1 FROM pragma_table_info(m.name) WHERE name = 'USER_ID')
"#;

/// `{table}` is a name from `TEST_LIST_TABLES_WITH_USER_ID`.
pub const TEST_COUNT_OTHER_USERS_ROWS_TEMPLATE: &str = "SELECT COUNT(*) FROM \"{table}\" WHERE USER_ID <> ?";
#[cfg(test)]
pub const TEST_KEY_STORE_UPDATE_PASSWORD_RESET_LOG: &str = "UPDATE PASSWORD_RESET_LOG SET TARGET_NAME = 'changed'";
#[cfg(test)]
pub const TEST_KEY_STORE_DELETE_PASSWORD_RESET_LOG: &str = "DELETE FROM PASSWORD_RESET_LOG";
#[cfg(test)]
pub const TEST_ENCRYPTED_DB_CREATE_TABLE: &str = "CREATE TABLE MEMOS_TEST (MEMO TEXT NOT NULL)";
#[cfg(test)]
pub const TEST_ENCRYPTED_DB_INSERT: &str = "INSERT INTO MEMOS_TEST (MEMO) VALUES ('secret memo')";
#[cfg(test)]
pub const TEST_ENCRYPTED_DB_SELECT: &str = "SELECT MEMO FROM MEMOS_TEST";

#[cfg(test)]
pub const TEST_AUTH_GET_USER_NAME_BY_ID: &str = "SELECT NAME FROM USERS WHERE USER_ID = 1";

#[cfg(test)]
pub const TEST_AUTH_GET_PASSWORD_BY_ID: &str = "SELECT PAW FROM USERS WHERE USER_ID = 1";

#[cfg(test)]
pub const TEST_AUTH_GET_ROLE_BY_ID: &str = "SELECT ROLE FROM USERS WHERE USER_ID = 1";

#[cfg(test)]
pub const TEST_CREATE_USERS_TABLE: &str = r#"
CREATE TABLE USERS (
    USER_ID INTEGER PRIMARY KEY,
    NAME TEXT NOT NULL,
    PAW TEXT NOT NULL,
    ROLE INTEGER NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME
)
"#;

// Test queries for category service
#[cfg(test)]
pub const TEST_CATEGORY_GET_CATEGORY2_NAME: &str = "SELECT CATEGORY2_NAME FROM CATEGORY2 WHERE USER_ID = ? AND CATEGORY2_CODE = ?";

#[cfg(test)]
pub const TEST_CATEGORY_GET_CATEGORY2_I18N_NAME: &str = "SELECT CATEGORY2_NAME_I18N FROM CATEGORY2_I18N WHERE USER_ID = ? AND CATEGORY2_CODE = ? AND LANG_CODE = ?";

#[cfg(test)]
pub const TEST_CATEGORY_GET_FIRST_CATEGORY2_CODE: &str = "SELECT CATEGORY2_CODE FROM CATEGORY2 WHERE USER_ID = ? LIMIT 1";

#[cfg(test)]
pub const TEST_CATEGORY_GET_CATEGORY3_NAME: &str = "SELECT CATEGORY3_NAME FROM CATEGORY3 WHERE USER_ID = ? AND CATEGORY3_CODE = ?";

// Test queries for account service
#[cfg(test)]
pub const TEST_ACCOUNT_CREATE_TEMPLATES_TABLE: &str = r#"
CREATE TABLE ACCOUNT_TEMPLATES (
    TEMPLATE_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TEMPLATE_CODE VARCHAR(50) NOT NULL UNIQUE,
    TEMPLATE_NAME_JA TEXT NOT NULL,
    TEMPLATE_NAME_EN TEXT NOT NULL,
    DISPLAY_ORDER INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now'))
)
"#;

#[cfg(test)]
pub const TEST_ACCOUNT_CREATE_ACCOUNTS_TABLE: &str = r#"
CREATE TABLE ACCOUNTS (
    ACCOUNT_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    ACCOUNT_CODE VARCHAR(50) NOT NULL,
    ACCOUNT_NAME TEXT NOT NULL,
    TEMPLATE_CODE VARCHAR(50) NOT NULL,
    INITIAL_BALANCE INTEGER DEFAULT 0,
    DISPLAY_ORDER INTEGER,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID),
    FOREIGN KEY (TEMPLATE_CODE) REFERENCES ACCOUNT_TEMPLATES(TEMPLATE_CODE),
    UNIQUE(USER_ID, ACCOUNT_CODE)
)
"#;

#[cfg(test)]
pub const TEST_ACCOUNT_INSERT_TEMPLATES: &str = r#"
INSERT INTO ACCOUNT_TEMPLATES (TEMPLATE_CODE, TEMPLATE_NAME_JA, TEMPLATE_NAME_EN, DISPLAY_ORDER)
VALUES 
('CASH', '現金', 'Cash', 1),
('BANK', '銀行口座', 'Bank Account', 2)
"#;

#[cfg(test)]
pub const TEST_INSERT_USER_ADMIN: &str = "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT) VALUES (1, 'admin', 'dummy', 0, datetime('now'))";

#[cfg(test)]
pub const TEST_INSERT_USER_GENERAL: &str = "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT) VALUES (2, 'testuser', 'dummy', 1, datetime('now'))";

/// Auto-increment USERS INSERT for the test helpers. Kept in one place so
/// a future USERS column addition only touches one statement (CodeRabbit
/// review on #123). Bind order: NAME, PAW, ROLE, ENTRY_DT.
#[cfg(test)]
pub const TEST_INSERT_USER: &str =
    "INSERT INTO USERS (NAME, PAW, ROLE, ENTRY_DT) VALUES (?, ?, ?, ?)";

#[cfg(test)]
pub const TEST_CATEGORY2_GET_DISPLAY_ORDER: &str = "SELECT DISPLAY_ORDER FROM CATEGORY2 WHERE USER_ID = ? AND CATEGORY2_CODE = ?";

#[cfg(test)]
pub const TEST_CATEGORY3_GET_DISPLAY_ORDER: &str = "SELECT DISPLAY_ORDER FROM CATEGORY3 WHERE USER_ID = ? AND CATEGORY3_CODE = ?";

#[cfg(test)]
pub const TEST_CATEGORY2_COUNT: &str = "SELECT COUNT(*) FROM CATEGORY2 WHERE USER_ID = ?";

#[cfg(test)]
pub const TEST_CATEGORY3_COUNT: &str = "SELECT COUNT(*) FROM CATEGORY3 WHERE USER_ID = ?";

#[cfg(test)]
pub const TEST_CREATE_CATEGORY2_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS CATEGORY2 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    DISPLAY_ORDER INTEGER NOT NULL,
    CATEGORY2_NAME VARCHAR(128) NOT NULL,
    IS_DISABLED INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE) ON DELETE CASCADE
)
"#;

#[cfg(test)]
pub const TEST_CREATE_CATEGORY3_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS CATEGORY3 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    CATEGORY3_CODE VARCHAR(64) NOT NULL,
    DISPLAY_ORDER INTEGER NOT NULL,
    CATEGORY3_NAME VARCHAR(128) NOT NULL,
    IS_DISABLED INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) REFERENCES CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) ON DELETE CASCADE
)
"#;

#[cfg(test)]
pub const TEST_CREATE_CATEGORY1_TABLE: &str = r#"
CREATE TABLE CATEGORY1 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY1_NAME VARCHAR(128) NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE),
    FOREIGN KEY(USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE
)
"#;

#[cfg(test)]
pub const TEST_INSERT_TEST_USER: &str = "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT) VALUES (1, 'testuser', 'hash', 0, datetime('now'))";

#[cfg(test)]
pub const TEST_INSERT_CATEGORY1: &str = "INSERT INTO CATEGORY1 (USER_ID, CATEGORY1_CODE, CATEGORY1_NAME, ENTRY_DT) VALUES (1, 'INCOME', '収入', datetime('now'))";

#[cfg(test)]
pub const TEST_INSERT_CATEGORY2: &str = "INSERT INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY2_NAME, DISPLAY_ORDER, ENTRY_DT) VALUES (1, 'INCOME', 'SALARY', '給料', 0, datetime('now'))";

#[cfg(test)]
pub const TEST_INSERT_CATEGORY3: &str = "INSERT INTO CATEGORY3 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, CATEGORY3_NAME, DISPLAY_ORDER, ENTRY_DT) VALUES (1, 'INCOME', 'SALARY', 'MONTHLY', '月給', 0, datetime('now'))";

#[cfg(test)]
pub const TEST_INSERT_TRANSACTION_HEADER: &str = r#"
INSERT INTO TRANSACTIONS_HEADER
(USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, TOTAL_AMOUNT, ENTRY_DT)
VALUES (1, 'INCOME', 'NONE', 'NONE', datetime('now'), 1000, datetime('now'))
"#;

#[cfg(test)]
pub const TEST_CREATE_OLD_TRANSACTIONS_DETAIL_TABLE: &str = r#"
CREATE TABLE TRANSACTIONS_DETAIL (
    DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TRANSACTION_ID INTEGER NOT NULL,
    CATEGORY2_CODE VARCHAR(50) NOT NULL,
    CATEGORY3_CODE VARCHAR(50) NOT NULL,
    ITEM_NAME TEXT NOT NULL,
    AMOUNT INTEGER NOT NULL,
    TAX_AMOUNT INTEGER DEFAULT 0,
    TAX_RATE INTEGER DEFAULT 8,
    MEMO_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    CHECK (ITEM_NAME != '')
)
"#;

#[cfg(test)]
pub const TEST_INSERT_TRANSACTION_DETAIL: &str = r#"
INSERT INTO TRANSACTIONS_DETAIL
(TRANSACTION_ID, CATEGORY2_CODE, CATEGORY3_CODE, ITEM_NAME, AMOUNT, ENTRY_DT)
VALUES (1, 'SALARY', 'MONTHLY', 'Test Item', 1000, datetime('now'))
"#;

#[cfg(test)]
pub const TEST_SELECT_MIGRATED_TRANSACTION_DETAIL: &str = "SELECT DETAIL_ID, TRANSACTION_ID, USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, ITEM_NAME, AMOUNT FROM TRANSACTIONS_DETAIL WHERE DETAIL_ID = 1";

// ============================================================================
// Category Initialization Queries
// ============================================================================

pub const CATEGORY_INSERT_CATEGORY1: &str = r#"
INSERT INTO CATEGORY1 (USER_ID, CATEGORY1_CODE, DISPLAY_ORDER, CATEGORY1_NAME, IS_DISABLED, ENTRY_DT) 
VALUES (?, ?, ?, ?, 0, ?)
"#;

pub const CATEGORY_INSERT_CATEGORY1_I18N: &str = r#"
INSERT INTO CATEGORY1_I18N (USER_ID, CATEGORY1_CODE, LANG_CODE, CATEGORY1_NAME_I18N, ENTRY_DT) 
VALUES (?, ?, ?, ?, ?)
"#;

// ============================================================================
// Test-only Data Setup Queries
// ============================================================================

// Test data setup queries
#[cfg(test)]
pub const TEST_CATEGORY_INSERT_CATEGORY1: &str = "INSERT INTO CATEGORY1 (USER_ID, CATEGORY1_CODE, DISPLAY_ORDER, CATEGORY1_NAME, IS_DISABLED, ENTRY_DT) VALUES (?, ?, ?, ?, ?, datetime('now'))";

#[cfg(test)]
pub const TEST_CATEGORY_INSERT_CATEGORY1_I18N: &str = "INSERT INTO CATEGORY1_I18N (USER_ID, CATEGORY1_CODE, LANG_CODE, CATEGORY1_NAME_I18N, ENTRY_DT) VALUES (?, ?, ?, ?, datetime('now'))";

#[cfg(test)]
pub const TEST_USER_GET_PASSWORD_BY_ID: &str = "SELECT PAW FROM USERS WHERE USER_ID = ?";

// ============================================================================
// Transaction Management Service Queries
// ============================================================================

// Transaction CRUD operations
// PR7 (Fable-5 #19): the legacy `TRANSACTION_INSERT` / `_SELECT_BY_ID`
// / `_UPDATE` constants targeted a `TRANSACTIONS` table that no
// migration ever created. The three service methods that used them
// (`add_transaction` / `get_transaction` / `update_transaction`) were
// unreachable from any Tauri command and have been deleted alongside
// this comment. `TRANSACTION_DELETE` below is kept because it targets
// the live `TRANSACTIONS_HEADER` table and backs `delete_transaction`.

pub const TRANSACTION_DELETE: &str = r#"
DELETE FROM TRANSACTIONS_HEADER 
WHERE USER_ID = ? AND TRANSACTION_ID = ?
"#;

// Transaction list queries (base queries - WHERE clause is built dynamically)
pub const TRANSACTION_COUNT_BASE: &str = "SELECT COUNT(*) FROM TRANSACTIONS_HEADER t WHERE ";

// The first `?` is the display language (CATEGORY1_I18N join, latent-scan2
// M8); bind it before the dynamic WHERE parameters.
pub const TRANSACTION_LIST_BASE: &str = r#"
SELECT
    t.TRANSACTION_ID, t.USER_ID, t.SHOP_ID, t.TRANSACTION_DATE,
    t.CATEGORY1_CODE, t.FROM_ACCOUNT_CODE, t.TO_ACCOUNT_CODE,
    t.TOTAL_AMOUNT, t.TAX_ROUNDING_TYPE, t.MEMO_ID, t.IS_SCHEDULED,
    COALESCE(c1i.CATEGORY1_NAME_I18N, c1.CATEGORY1_NAME) as CATEGORY1_NAME,
    a1.ACCOUNT_NAME as FROM_ACCOUNT_NAME,
    a2.ACCOUNT_NAME as TO_ACCOUNT_NAME,
    m.MEMO_TEXT,
    -- The list's description: the item name of the first detail (the
    -- detail screen's order) and how many details there are.
    (SELECT fd.ITEM_NAME FROM TRANSACTIONS_DETAIL fd
      WHERE fd.TRANSACTION_ID = t.TRANSACTION_ID AND fd.USER_ID = t.USER_ID
      ORDER BY fd.DETAIL_ID LIMIT 1) as FIRST_ITEM_NAME,
    (SELECT COUNT(*) FROM TRANSACTIONS_DETAIL cd
      WHERE cd.TRANSACTION_ID = t.TRANSACTION_ID AND cd.USER_ID = t.USER_ID) as DETAIL_COUNT,
    CASE
        WHEN EXISTS (SELECT 1 FROM TRANSACTION_CANCELLATIONS tc
                     WHERE tc.EXPENSE_TRANSACTION_ID = t.TRANSACTION_ID) THEN 'expense'
        WHEN EXISTS (SELECT 1 FROM TRANSACTION_CANCELLATIONS tc
                     WHERE tc.REFUND_TRANSACTION_ID = t.TRANSACTION_ID) THEN 'refund'
    END as CANCEL_ROLE
FROM TRANSACTIONS_HEADER t
LEFT JOIN CATEGORY1 c1 ON t.USER_ID = c1.USER_ID AND t.CATEGORY1_CODE = c1.CATEGORY1_CODE
LEFT JOIN CATEGORY1_I18N c1i ON t.USER_ID = c1i.USER_ID
    AND t.CATEGORY1_CODE = c1i.CATEGORY1_CODE AND c1i.LANG_CODE = ?
LEFT JOIN ACCOUNTS a1 ON t.USER_ID = a1.USER_ID AND t.FROM_ACCOUNT_CODE = a1.ACCOUNT_CODE
LEFT JOIN ACCOUNTS a2 ON t.USER_ID = a2.USER_ID AND t.TO_ACCOUNT_CODE = a2.ACCOUNT_CODE
LEFT JOIN MEMOS m ON t.MEMO_ID = m.MEMO_ID
WHERE 
"#;

pub const TRANSACTION_LIST_ORDER: &str = " ORDER BY t.TRANSACTION_DATE DESC, t.TRANSACTION_ID DESC";

// Keyword filter: substring match against memo text on the header row and
// on any detail row of the header. Two `?` placeholders — bind the same
// escaped LIKE pattern twice. Paired with `ESCAPE '\'` so caller-supplied
// LIKE metacharacters (`%`, `_`, `\`) match literally.
pub const TRANSACTION_KEYWORD_MEMO_FILTER: &str = r"(EXISTS (SELECT 1 FROM MEMOS mh
    WHERE mh.MEMO_ID = t.MEMO_ID
      AND mh.MEMO_TEXT LIKE ? ESCAPE '\')
   OR EXISTS (SELECT 1 FROM TRANSACTIONS_DETAIL td
    JOIN MEMOS md ON md.MEMO_ID = td.MEMO_ID
    WHERE td.USER_ID = t.USER_ID
      AND td.TRANSACTION_ID = t.TRANSACTION_ID
      AND md.MEMO_TEXT LIKE ? ESCAPE '\'))";


// ============================================================================
// Field Encryption Removal Migration
// ============================================================================

/// The table of the field-by-field encryption of versions before 3.0.0,
/// which never had a field registered. Whole files are encrypted now.
pub const DB_DROP_ENCRYPTED_FIELDS: &str = "DROP TABLE IF EXISTS ENCRYPTED_FIELDS";

/// Whether USERS still has the salt column of that encryption.
pub const DB_COUNT_USERS_ENCRYPTION_SALT_COLUMN: &str =
    "SELECT COUNT(*) FROM pragma_table_info('USERS') WHERE name = 'ENCRYPTION_SALT'";

pub const DB_DROP_USERS_ENCRYPTION_SALT: &str = "ALTER TABLE USERS DROP COLUMN ENCRYPTION_SALT";

// ============================================================================
// Transaction Tables Migration
// ============================================================================

pub const CREATE_MEMOS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS MEMOS (
    MEMO_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    MEMO_TEXT TEXT NOT NULL,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    CHECK (MEMO_TEXT != '')
)
"#;

pub const CREATE_TRANSACTIONS_HEADER_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS TRANSACTIONS_HEADER (
    TRANSACTION_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_ID INTEGER,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    FROM_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TO_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TRANSACTION_DATE DATETIME NOT NULL,
    TOTAL_AMOUNT INTEGER NOT NULL,
    TAX_ROUNDING_TYPE INTEGER DEFAULT 0,
    TAX_INCLUDED_TYPE INTEGER DEFAULT 1 NOT NULL,
    MEMO_ID INTEGER,
    IS_DISABLED INTEGER DEFAULT 0,
    IS_SCHEDULED INTEGER DEFAULT 0,
    RULE_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE),
    FOREIGN KEY (USER_ID, FROM_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE),
    FOREIGN KEY (USER_ID, TO_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE)
)
"#;

/// First and last seeded Japanese holiday (YYYY-MM-DD); both NULL when none
/// are seeded. Bounds the years a recurring rule may cover (latent-audit
/// M15).
pub const HOLIDAYS_STANDARD_JP_DATE_RANGE: &str =
    "SELECT MIN(HOLIDAY_DATE), MAX(HOLIDAY_DATE) FROM HOLIDAYS_STANDARD WHERE LOCALE = 'JP'";

/// Remove the seeded Japanese holidays in a date range, so the startup
/// seeding can write them again from the holiday library and correct rows
/// an older build stored (scan2-R3). Binds: (first_date, last_date).
pub const HOLIDAYS_STANDARD_JP_DELETE_RANGE: &str =
    "DELETE FROM HOLIDAYS_STANDARD WHERE LOCALE = 'JP' AND HOLIDAY_DATE BETWEEN ? AND ?";

/// Seed one Japanese holiday. Binds: (holiday_date, holiday_name).
pub const HOLIDAYS_STANDARD_JP_INSERT: &str =
    "INSERT OR IGNORE INTO HOLIDAYS_STANDARD (LOCALE, HOLIDAY_DATE, HOLIDAY_NAME) VALUES ('JP', ?, ?)";

/// Does the transaction have any detail? Binds: (transaction_id).
pub const TRANSACTION_HAS_DETAILS: &str =
    "SELECT EXISTS (SELECT 1 FROM TRANSACTIONS_DETAIL WHERE TRANSACTION_ID = ?)";

/// Headers whose category1 disagrees with their details, where all the
/// details share one category1 that exists for the user (latent-audit M2).
/// Returns (TRANSACTION_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE,
/// TO_ACCOUNT_CODE, DETAIL_CATEGORY1).
pub const TRANSACTION_HEADERS_WITH_CATEGORY1_MISMATCH: &str = r#"
SELECT m.TRANSACTION_ID, m.CATEGORY1_CODE, m.FROM_ACCOUNT_CODE, m.TO_ACCOUNT_CODE, m.DETAIL_CATEGORY1
FROM (
    SELECT th.TRANSACTION_ID, th.USER_ID, th.CATEGORY1_CODE,
           th.FROM_ACCOUNT_CODE, th.TO_ACCOUNT_CODE,
           MIN(td.CATEGORY1_CODE) AS DETAIL_CATEGORY1,
           COUNT(DISTINCT td.CATEGORY1_CODE) AS DETAIL_CATEGORY1_COUNT
    FROM TRANSACTIONS_HEADER th
    JOIN TRANSACTIONS_DETAIL td ON td.TRANSACTION_ID = th.TRANSACTION_ID
    GROUP BY th.TRANSACTION_ID
) m
WHERE m.DETAIL_CATEGORY1_COUNT = 1
  AND m.DETAIL_CATEGORY1 <> m.CATEGORY1_CODE
  AND EXISTS (
      SELECT 1 FROM CATEGORY1 c
      WHERE c.USER_ID = m.USER_ID AND c.CATEGORY1_CODE = m.DETAIL_CATEGORY1
  )
"#;

/// Binds: (category1_code, from_account_code, to_account_code, transaction_id).
pub const TRANSACTION_HEADER_SET_CATEGORY1_AND_ACCOUNTS: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET CATEGORY1_CODE = ?, FROM_ACCOUNT_CODE = ?, TO_ACCOUNT_CODE = ?, UPDATE_DT = datetime('now')
WHERE TRANSACTION_ID = ?
"#;

pub const CREATE_TRANSACTIONS_DETAIL_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS TRANSACTIONS_DETAIL (
    DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TRANSACTION_ID INTEGER NOT NULL,
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    CATEGORY2_CODE VARCHAR(50),
    CATEGORY3_CODE VARCHAR(50),
    ITEM_NAME TEXT NOT NULL,
    AMOUNT INTEGER NOT NULL,
    TAX_AMOUNT INTEGER DEFAULT 0,
    TAX_RATE INTEGER DEFAULT 8,
    AMOUNT_INCLUDING_TAX INTEGER,
    PRODUCT_ID INTEGER,
    MEMO_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    FOREIGN KEY (PRODUCT_ID) REFERENCES PRODUCTS(PRODUCT_ID) ON DELETE SET NULL,
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    CHECK (ITEM_NAME != '')
)
"#;

// ============================================================================
// Transaction Detail Table Migration Queries
// ============================================================================

pub const CHECK_TRANSACTIONS_DETAIL_HAS_USER_ID: &str = r#"
SELECT COUNT(*) as count
FROM pragma_table_info('TRANSACTIONS_DETAIL')
WHERE name = 'USER_ID'
"#;

pub const MIGRATE_TRANSACTIONS_DETAIL_CREATE_NEW: &str = r#"
CREATE TABLE TRANSACTIONS_DETAIL_NEW (
    DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TRANSACTION_ID INTEGER NOT NULL,
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    CATEGORY2_CODE VARCHAR(50),
    CATEGORY3_CODE VARCHAR(50),
    ITEM_NAME TEXT NOT NULL,
    AMOUNT INTEGER NOT NULL,
    TAX_AMOUNT INTEGER DEFAULT 0,
    TAX_RATE INTEGER DEFAULT 8,
    AMOUNT_INCLUDING_TAX INTEGER,
    PRODUCT_ID INTEGER,
    MEMO_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    FOREIGN KEY (PRODUCT_ID) REFERENCES PRODUCTS(PRODUCT_ID) ON DELETE SET NULL,
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    CHECK (ITEM_NAME != '')
)
"#;

pub const MIGRATE_TRANSACTIONS_DETAIL_COPY_DATA: &str = r#"
INSERT INTO TRANSACTIONS_DETAIL_NEW (
    DETAIL_ID, TRANSACTION_ID, USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE,
    ITEM_NAME, AMOUNT, TAX_AMOUNT, TAX_RATE, MEMO_ID, ENTRY_DT, UPDATE_DT
)
SELECT
    d.DETAIL_ID, d.TRANSACTION_ID, h.USER_ID, h.CATEGORY1_CODE, d.CATEGORY2_CODE, d.CATEGORY3_CODE,
    d.ITEM_NAME, d.AMOUNT, d.TAX_AMOUNT, d.TAX_RATE, d.MEMO_ID, d.ENTRY_DT, d.UPDATE_DT
FROM TRANSACTIONS_DETAIL d
INNER JOIN TRANSACTIONS_HEADER h ON d.TRANSACTION_ID = h.TRANSACTION_ID
"#;

pub const MIGRATE_TRANSACTIONS_DETAIL_DROP_OLD: &str = "DROP TABLE TRANSACTIONS_DETAIL";

pub const MIGRATE_TRANSACTIONS_DETAIL_RENAME_NEW: &str = "ALTER TABLE TRANSACTIONS_DETAIL_NEW RENAME TO TRANSACTIONS_DETAIL";

/// Rebuilding TRANSACTIONS_DETAIL (CREATE_NEW, DROP_OLD, RENAME_NEW) drops the
/// indexes that were on the old table. These put back the two that
/// dbaccess.sql declares, with the same names and columns.
pub const MIGRATE_TRANSACTIONS_DETAIL_CREATE_TRANSACTION_INDEX: &str =
    "CREATE INDEX IF NOT EXISTS idx_transactions_detail_transaction ON TRANSACTIONS_DETAIL(TRANSACTION_ID)";

pub const MIGRATE_TRANSACTIONS_DETAIL_CREATE_CATEGORIES_INDEX: &str =
    "CREATE INDEX IF NOT EXISTS idx_transactions_detail_categories ON TRANSACTIONS_DETAIL(CATEGORY2_CODE, CATEGORY3_CODE)";

// PR15 (Fable-5 #20): SHOPS `UNIQUE(USER_ID, SHOP_NAME)` migration.
// dbaccess.sql adds the inline constraint for fresh installs; these
// constants back the idempotent migration for existing DBs.

/// Any pre-existing unique index (auto-index from an inline UNIQUE or a
/// manually created one from a previous migration run) that covers
/// exactly `(USER_ID, SHOP_NAME)`. The migration skips its work when
/// this returns > 0.
pub const SHOPS_HAS_UNIQUE_USER_NAME_INDEX: &str = r#"
SELECT COUNT(*)
FROM sqlite_master m
WHERE m.type = 'index'
  AND m.tbl_name = 'SHOPS'
  AND EXISTS (
      SELECT 1 FROM pragma_index_list('SHOPS') il
      WHERE il.name = m.name AND il."unique" = 1
  )
  AND (
      SELECT GROUP_CONCAT(name, ',') FROM (
          SELECT name FROM pragma_index_info(m.name) ORDER BY seqno
      )
  ) = 'USER_ID,SHOP_NAME'
"#;

/// Repoint every TRANSACTIONS_HEADER.SHOP_ID that references a
/// non-survivor SHOPS row onto the survivor of its (USER_ID, SHOP_NAME)
/// group. Devin #118 review: shops are soft-deleted (SHOP_DELETE_LOGICAL
/// sets IS_DISABLED=1), and the add-time dedup check only counts
/// IS_DISABLED=0 rows, so a legitimate DB can carry a disabled old row
/// (smaller id) and an active re-created row (larger id). The survivor
/// prefers `IS_DISABLED=0` first, then smallest `SHOP_ID` — so the
/// currently-visible shop always wins and only-disabled groups fall
/// back to the smallest id.
pub const MIGRATE_SHOPS_UNIQUE_REPOINT_HEADER: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET SHOP_ID = (
    SELECT s_survivor.SHOP_ID
    FROM SHOPS s_survivor
    WHERE s_survivor.USER_ID = (
              SELECT USER_ID FROM SHOPS WHERE SHOP_ID = TRANSACTIONS_HEADER.SHOP_ID
          )
      AND s_survivor.SHOP_NAME = (
              SELECT SHOP_NAME FROM SHOPS WHERE SHOP_ID = TRANSACTIONS_HEADER.SHOP_ID
          )
    ORDER BY s_survivor.IS_DISABLED ASC, s_survivor.SHOP_ID ASC
    LIMIT 1
)
WHERE SHOP_ID IN (
    SELECT s.SHOP_ID FROM SHOPS s
    WHERE EXISTS (
        SELECT 1 FROM SHOPS s2
        WHERE s2.USER_ID = s.USER_ID
          AND s2.SHOP_NAME = s.SHOP_NAME
          AND (s2.IS_DISABLED < s.IS_DISABLED
               OR (s2.IS_DISABLED = s.IS_DISABLED AND s2.SHOP_ID < s.SHOP_ID))
    )
)
"#;

/// Same shape as [`MIGRATE_SHOPS_UNIQUE_REPOINT_HEADER`] for the
/// recurring-rule table — including the active-preferred survivor rule.
pub const MIGRATE_SHOPS_UNIQUE_REPOINT_RECURRING: &str = r#"
UPDATE RECURRING_RULES
SET SHOP_ID = (
    SELECT s_survivor.SHOP_ID
    FROM SHOPS s_survivor
    WHERE s_survivor.USER_ID = (
              SELECT USER_ID FROM SHOPS WHERE SHOP_ID = RECURRING_RULES.SHOP_ID
          )
      AND s_survivor.SHOP_NAME = (
              SELECT SHOP_NAME FROM SHOPS WHERE SHOP_ID = RECURRING_RULES.SHOP_ID
          )
    ORDER BY s_survivor.IS_DISABLED ASC, s_survivor.SHOP_ID ASC
    LIMIT 1
)
WHERE SHOP_ID IN (
    SELECT s.SHOP_ID FROM SHOPS s
    WHERE EXISTS (
        SELECT 1 FROM SHOPS s2
        WHERE s2.USER_ID = s.USER_ID
          AND s2.SHOP_NAME = s.SHOP_NAME
          AND (s2.IS_DISABLED < s.IS_DISABLED
               OR (s2.IS_DISABLED = s.IS_DISABLED AND s2.SHOP_ID < s.SHOP_ID))
    )
)
"#;

/// Delete non-survivor SHOPS rows within each (USER_ID, SHOP_NAME)
/// group, using the same active-preferred ordering as the repoint
/// steps above. Safe to run after the repoint — no live reference is
/// left pointing at the doomed rows.
pub const MIGRATE_SHOPS_UNIQUE_DELETE_DUPLICATES: &str = r#"
DELETE FROM SHOPS
WHERE EXISTS (
    SELECT 1 FROM SHOPS s2
    WHERE s2.USER_ID = SHOPS.USER_ID
      AND s2.SHOP_NAME = SHOPS.SHOP_NAME
      AND (s2.IS_DISABLED < SHOPS.IS_DISABLED
           OR (s2.IS_DISABLED = SHOPS.IS_DISABLED AND s2.SHOP_ID < SHOPS.SHOP_ID))
)
"#;

/// Create the unique index that enforces (USER_ID, SHOP_NAME) going
/// forward. `IF NOT EXISTS` makes the migration itself re-runnable.
pub const MIGRATE_SHOPS_UNIQUE_CREATE_INDEX: &str = r#"
CREATE UNIQUE INDEX IF NOT EXISTS idx_shops_user_unique_name
    ON SHOPS(USER_ID, SHOP_NAME)
"#;

// Fable-5 review #11: SHOPS `FOREIGN KEY (USER_ID) REFERENCES USERS`
// missing `ON DELETE CASCADE`. Sibling master tables (ACCOUNTS,
// PRODUCTS, MANUFACTURERS, TRANSACTIONS_HEADER, MEMOS) all cascade
// on user deletion, so deleting a user with SHOPS rows fails with
// `FOREIGN KEY constraint failed` and aborts the whole DELETE.
// SQLite has no `ALTER TABLE ... ADD/MODIFY FOREIGN KEY` — the FK
// clause is baked into the CREATE statement — so the migration
// recreates the table with the same shape plus the CASCADE clause,
// copies every row, drops the old table, renames the new one, and
// restores the indexes.

/// Any FK entry from SHOPS to USERS whose `on_delete` action is
/// `CASCADE`. Zero means the migration must run; > 0 means fresh
/// installs and previously-migrated DBs — both no-ops.
pub const SHOPS_HAS_USER_CASCADE_FK: &str = r#"
SELECT COUNT(*)
FROM pragma_foreign_key_list('SHOPS')
WHERE "table" = 'USERS' AND on_delete = 'CASCADE'
"#;

/// Recreate SHOPS with the CASCADE FK (and the sibling UNIQUE
/// constraint already added by `migrate_shops_unique`). This is a
/// pure DDL step — the shape mirrors `res/sql/dbaccess.sql` exactly
/// except for the auto-generated column list order guarantee. Kept
/// as a plain CREATE (not `IF NOT EXISTS`) because the migration
/// only reaches this statement after asserting the new name is free.
pub const MIGRATE_SHOPS_CASCADE_CREATE_NEW_TABLE: &str = r#"
CREATE TABLE SHOPS_NEW (
    SHOP_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_NAME TEXT NOT NULL,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    UNIQUE(USER_ID, SHOP_NAME)
)
"#;

/// Copy every SHOPS row into SHOPS_NEW verbatim. Column list spelled
/// out so the copy stays correct even if a later migration appends a
/// column to `SHOPS_NEW` without touching this constant — the extra
/// column would take its DEFAULT and the old rows would still line
/// up on the original columns.
pub const MIGRATE_SHOPS_CASCADE_COPY_ROWS: &str = r#"
INSERT INTO SHOPS_NEW
    (SHOP_ID, USER_ID, SHOP_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT)
SELECT
    SHOP_ID, USER_ID, SHOP_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM SHOPS
"#;

pub const MIGRATE_SHOPS_CASCADE_DROP_OLD_TABLE: &str = "DROP TABLE SHOPS";

pub const MIGRATE_SHOPS_CASCADE_RENAME_TABLE: &str = "ALTER TABLE SHOPS_NEW RENAME TO SHOPS";

/// FK enforcement is per-connection in SQLite. The SHOPS cascade
/// migration flips it off for the recreate step (DROP would otherwise
/// trip the parent-check from tables that reference SHOPS.SHOP_ID) and
/// flips it back on before returning. Kept as constants so the test
/// path and the production path share the exact strings — CodeRabbit
/// on #128: "SQL literals in db.rs" belong in `sql_queries.rs` so a
/// future PRAGMA rename can't drift between the two.
pub const PRAGMA_FOREIGN_KEYS_OFF: &str = "PRAGMA foreign_keys = OFF";
pub const PRAGMA_FOREIGN_KEYS_ON: &str = "PRAGMA foreign_keys = ON";

/// Reports one row per FK violation across the whole DB. The SHOPS
/// cascade migration runs it before the recreate and again inside the
/// transaction before COMMIT, and fails only on violations the recreate
/// added, so a botched copy is rolled back while older, unrelated
/// violations do not block startup.
pub const PRAGMA_FOREIGN_KEY_CHECK: &str = "PRAGMA foreign_key_check";

/// Recreate the non-unique index dropped along with the old table.
/// The inline `UNIQUE(USER_ID, SHOP_NAME)` on the new table already
/// gives us the auto-index for the unique constraint; the
/// `idx_shops_user_unique_name` created by `migrate_shops_unique` is
/// then re-created with `IF NOT EXISTS` for extra safety on DBs that
/// used to depend on it by name.
pub const MIGRATE_SHOPS_CASCADE_CREATE_USER_ORDER_INDEX: &str = r#"
CREATE INDEX IF NOT EXISTS idx_shops_user
    ON SHOPS(USER_ID, DISPLAY_ORDER)
"#;

// Check if CATEGORY2_CODE has NOT NULL constraint (notnull=1 means NOT NULL)
pub const CHECK_CATEGORY2_NOT_NULL: &str = r#"
SELECT COALESCE(MAX("notnull"), 0) as is_not_null
FROM pragma_table_info('TRANSACTIONS_DETAIL')
WHERE name = 'CATEGORY2_CODE'
"#;

// Copy data preserving AMOUNT_INCLUDING_TAX for nullable migration
pub const MIGRATE_NULLABLE_CATEGORY_COPY_DATA: &str = r#"
INSERT INTO TRANSACTIONS_DETAIL_NEW (
    DETAIL_ID, TRANSACTION_ID, USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE,
    ITEM_NAME, AMOUNT, TAX_AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX, MEMO_ID, ENTRY_DT, UPDATE_DT
)
SELECT
    DETAIL_ID, TRANSACTION_ID, USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE,
    ITEM_NAME, AMOUNT, TAX_AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX, MEMO_ID, ENTRY_DT, UPDATE_DT
FROM TRANSACTIONS_DETAIL
"#;

// ============================================================================
// Recurring Scheduled Transactions Tables (v2.1.0)
// ============================================================================

// Holds the cycle definition + HEADER template fields for one recurring rule.
// MONTH_DAY_RULE_TYPE distinguishes the four MonthlyDayRule variants and
// supersedes the older IS_END_OF_MONTH flag (which lacked DayOfMonthOrEnd).
// Group membership of generated occurrences is established by the RULE_ID
// foreign key on each TRANSACTIONS_HEADER row (no linked-list bookkeeping).
pub const CREATE_RECURRING_RULES_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS RECURRING_RULES (
    RULE_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    RULE_NAME TEXT,
    PERIOD_UNIT TEXT NOT NULL,
    PERIOD_INTERVAL INTEGER NOT NULL,
    ANCHOR_DATE DATE,
    DAY_OF_WEEK INTEGER,
    MONTH_DAY_RULE_TYPE TEXT,
    DAY_OF_MONTH INTEGER,
    WEEK_OF_MONTH INTEGER,
    MONTH_OF_YEAR INTEGER,
    HOLIDAY_SHIFT_TYPE INTEGER DEFAULT 0,
    START_DATE DATE NOT NULL,
    END_DATE DATE NOT NULL,
    SHOP_ID INTEGER,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    FROM_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TO_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TOTAL_AMOUNT INTEGER NOT NULL,
    TAX_ROUNDING_TYPE INTEGER DEFAULT 0,
    TAX_INCLUDED_TYPE INTEGER DEFAULT 1 NOT NULL,
    MEMO_ID INTEGER,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE),
    FOREIGN KEY (USER_ID, FROM_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE),
    FOREIGN KEY (USER_ID, TO_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE)
)
"#;

// 1:1 with RECURRING_RULES enforced by RULE_ID UNIQUE (DB-level prong of the
// triple defense; frontend + backend validation are the other two).
pub const CREATE_RECURRING_RULE_DETAILS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS RECURRING_RULE_DETAILS (
    RULE_DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    RULE_ID INTEGER NOT NULL UNIQUE,
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    CATEGORY2_CODE VARCHAR(50),
    CATEGORY3_CODE VARCHAR(50),
    ITEM_NAME TEXT NOT NULL,
    AMOUNT INTEGER NOT NULL,
    TAX_AMOUNT INTEGER DEFAULT 0,
    TAX_RATE INTEGER DEFAULT 8,
    AMOUNT_INCLUDING_TAX INTEGER,
    MEMO_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (RULE_ID) REFERENCES RECURRING_RULES(RULE_ID) ON DELETE CASCADE,
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    CHECK (ITEM_NAME != '')
)
"#;

// System-defined holidays (e.g. transcribed from the jpholiday crate).
pub const CREATE_HOLIDAYS_STANDARD_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS HOLIDAYS_STANDARD (
    STANDARD_HOLIDAY_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    LOCALE TEXT NOT NULL,
    HOLIDAY_DATE DATE NOT NULL,
    HOLIDAY_NAME TEXT NOT NULL,
    UNIQUE (LOCALE, HOLIDAY_DATE)
)
"#;

// User-added holidays (company holidays, personal days off, etc).
pub const CREATE_HOLIDAYS_USER_CUSTOM_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS HOLIDAYS_USER_CUSTOM (
    USER_HOLIDAY_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    HOLIDAY_DATE DATE NOT NULL,
    HOLIDAY_NAME TEXT NOT NULL,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    UNIQUE (USER_ID, HOLIDAY_DATE)
)
"#;

// ============================================================================
// Recurring Scheduled Transactions Queries (v2.1.0)
// ============================================================================

// Bind order matches the create_rule_with_instances() service. FIRST_TRANSACTION_ID
// stays NULL on insert and is patched after the first instance is generated.
// ENTRY_DT is set here (UTC) rather than left to the column default, which is
// local time in databases created before the timestamps were unified.
pub const RECURRING_RULES_INSERT: &str = r#"
INSERT INTO RECURRING_RULES (
    USER_ID, RULE_NAME,
    PERIOD_UNIT, PERIOD_INTERVAL,
    ANCHOR_DATE, DAY_OF_WEEK, MONTH_DAY_RULE_TYPE,
    DAY_OF_MONTH, WEEK_OF_MONTH, MONTH_OF_YEAR,
    HOLIDAY_SHIFT_TYPE,
    START_DATE, END_DATE,
    SHOP_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE,
    TOTAL_AMOUNT, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, MEMO_ID,
    ENTRY_DT
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now'))
"#;

pub const RECURRING_RULE_DETAILS_INSERT: &str = r#"
INSERT INTO RECURRING_RULE_DETAILS (
    RULE_ID, USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE,
    ITEM_NAME, AMOUNT, TAX_AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX, MEMO_ID
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
"#;

// HEADER insert for a generated occurrence: IS_SCHEDULED is fixed to 1 here so
// callers cannot accidentally write a non-scheduled row through this path.
// RULE_ID is the only group identifier — no linked-list bookkeeping.
pub const TRANSACTIONS_HEADER_INSERT_FOR_RECURRING: &str = r#"
INSERT INTO TRANSACTIONS_HEADER (
    USER_ID, SHOP_ID, TRANSACTION_DATE, CATEGORY1_CODE,
    FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE,
    TOTAL_AMOUNT, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, MEMO_ID,
    IS_SCHEDULED, RULE_ID, ENTRY_DT
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, datetime('now'))
"#;

// Cascade-delete path for a recurring rule: drop the rule's still-scheduled
// HEADERs (their DETAILs cascade via the existing FK). Occurrences the user
// already confirmed (IS_SCHEDULED = 0) are real transactions and must
// survive (latent-audit H2) — the caller detaches them with
// TRANSACTIONS_HEADER_DETACH_FROM_RULE, then DELETEs the RECURRING_RULES row
// (which cascades RECURRING_RULE_DETAILS).
pub const TRANSACTIONS_HEADER_DELETE_BY_RULE: &str = r#"
DELETE FROM TRANSACTIONS_HEADER
WHERE RULE_ID = ? AND USER_ID = ? AND IS_SCHEDULED = 1
"#;

// Detach-mode path: orphan generated HEADERs from the rule before the rule
// goes away. Used when the user wants to remove the rule template but keep
// the already-generated occurrences as standalone scheduled transactions.
// On new DBs the FK ON DELETE SET NULL would do this automatically; we run
// it explicitly so older DBs (created before the FK existed) behave the same.
pub const TRANSACTIONS_HEADER_DETACH_FROM_RULE: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET RULE_ID = NULL
WHERE RULE_ID = ? AND USER_ID = ?
"#;

pub const RECURRING_RULES_DELETE: &str = r#"
DELETE FROM RECURRING_RULES
WHERE RULE_ID = ? AND USER_ID = ?
"#;

// List active recurring rules for a user, with the number of occurrences
// each one has currently materialized in TRANSACTIONS_HEADER. The LEFT JOIN
// keeps rules that have not generated any rows yet (count = 0).
pub const RECURRING_RULES_LIST_BY_USER: &str = r#"
SELECT
    r.RULE_ID,
    r.RULE_NAME,
    r.PERIOD_UNIT,
    r.PERIOD_INTERVAL,
    r.START_DATE,
    r.END_DATE,
    r.TOTAL_AMOUNT,
    r.HOLIDAY_SHIFT_TYPE,
    COUNT(h.TRANSACTION_ID) AS OCCURRENCE_COUNT
FROM RECURRING_RULES r
LEFT JOIN TRANSACTIONS_HEADER h
    ON h.RULE_ID = r.RULE_ID AND h.IS_SCHEDULED = 1
WHERE r.USER_ID = ? AND COALESCE(r.IS_DISABLED, 0) = 0
GROUP BY r.RULE_ID
ORDER BY r.RULE_ID DESC
"#;

// ============================================================================
// Unspecified Master Data Insertion
// ============================================================================

pub const INSERT_UNSPECIFIED_ACCOUNT: &str = r#"
INSERT OR IGNORE INTO ACCOUNTS (USER_ID, ACCOUNT_CODE, ACCOUNT_NAME, TEMPLATE_CODE, INITIAL_BALANCE, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT)
VALUES (?, 'NONE', '指定なし', 'NONE', 0, 0, 0, datetime('now'))
"#;

pub const INSERT_UNSPECIFIED_CATEGORY2: &str = r#"
INSERT OR IGNORE INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY2_NAME, DISPLAY_ORDER, ENTRY_DT)
SELECT USER_ID, CATEGORY1_CODE, 'NONE', '指定なし', 0, datetime('now')
FROM CATEGORY1
WHERE USER_ID = ?
"#;

pub const INSERT_UNSPECIFIED_CATEGORY3: &str = r#"
INSERT OR IGNORE INTO CATEGORY3 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, CATEGORY3_NAME, DISPLAY_ORDER, ENTRY_DT)
SELECT USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, 'NONE', '指定なし', 0, datetime('now')
FROM CATEGORY2
WHERE USER_ID = ?
"#;

// ============================================================================
// Transaction Header Queries
// ============================================================================

pub const TRANSACTION_HEADER_INSERT: &str = r#"
INSERT INTO TRANSACTIONS_HEADER (
    USER_ID, SHOP_ID, TRANSACTION_DATE, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE,
    TOTAL_AMOUNT, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, MEMO_ID, IS_SCHEDULED, ENTRY_DT
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now'))
"#;

pub const TRANSACTION_HEADER_GET_BY_ID: &str = r#"
SELECT TRANSACTION_ID, USER_ID, SHOP_ID, TRANSACTION_DATE, CATEGORY1_CODE,
       FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TOTAL_AMOUNT, TAX_ROUNDING_TYPE,
       TAX_INCLUDED_TYPE, MEMO_ID, IS_DISABLED, IS_SCHEDULED, ENTRY_DT, UPDATE_DT
FROM TRANSACTIONS_HEADER
WHERE TRANSACTION_ID = ? AND USER_ID = ?
"#;

pub const TRANSACTION_HEADER_GET_BY_ID_WITH_MEMO: &str = r#"
SELECT
    t.TRANSACTION_ID, t.USER_ID, t.SHOP_ID, t.TRANSACTION_DATE, t.CATEGORY1_CODE,
    t.FROM_ACCOUNT_CODE, t.TO_ACCOUNT_CODE, t.TOTAL_AMOUNT, t.TAX_ROUNDING_TYPE,
    t.TAX_INCLUDED_TYPE, t.MEMO_ID, t.IS_DISABLED, t.IS_SCHEDULED, t.ENTRY_DT, t.UPDATE_DT,
    m.MEMO_TEXT
FROM TRANSACTIONS_HEADER t
LEFT JOIN MEMOS m ON t.MEMO_ID = m.MEMO_ID
WHERE t.TRANSACTION_ID = ? AND t.USER_ID = ?
"#;

/// `IS_SCHEDULED = COALESCE(?, IS_SCHEDULED)`: the edit modal's "scheduled"
/// checkbox is persisted (latent-audit M1); a caller that passes NULL keeps
/// the stored flag.
pub const TRANSACTION_HEADER_UPDATE: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET SHOP_ID = ?, TRANSACTION_DATE = ?, CATEGORY1_CODE = ?, FROM_ACCOUNT_CODE = ?,
    TO_ACCOUNT_CODE = ?, TOTAL_AMOUNT = ?, TAX_ROUNDING_TYPE = ?, TAX_INCLUDED_TYPE = ?,
    MEMO_ID = ?, IS_SCHEDULED = COALESCE(?, IS_SCHEDULED), UPDATE_DT = datetime('now')
WHERE TRANSACTION_ID = ? AND USER_ID = ?
"#;

/// Startup backfill (latent-audit H5): fill `AMOUNT_INCLUDING_TAX` on detail
/// rows written before the column existed (NULL) or saved with the `0`
/// empty-input sentinel on a non-zero row. `AMOUNT` is always tax-excluded,
/// so the tax-included value is `AMOUNT + TAX_AMOUNT`; when `TAX_AMOUNT` was
/// never stored (0) on a taxed row, the tax is recomputed from `TAX_RATE`
/// under the parent header's `TAX_ROUNDING_TYPE` and written back to
/// `TAX_AMOUNT` too. SQLite evaluates every SET expression against the old
/// row, so both columns see the same pre-update values. Idempotent: rows
/// with a populated `AMOUNT_INCLUDING_TAX` are not touched.
///
/// Binds: TAX_ROUND_HALF_UP, TAX_ROUND_UP (for each of the two SET clauses).
pub const TRANSACTION_DETAIL_BACKFILL_AMOUNT_INCLUDING_TAX: &str = r#"
UPDATE TRANSACTIONS_DETAIL
SET TAX_AMOUNT = CASE
        WHEN COALESCE(TAX_AMOUNT, 0) > 0 OR TAX_RATE <= 0 THEN COALESCE(TAX_AMOUNT, 0)
        ELSE CASE (SELECT th.TAX_ROUNDING_TYPE FROM TRANSACTIONS_HEADER th
                   WHERE th.TRANSACTION_ID = TRANSACTIONS_DETAIL.TRANSACTION_ID
                     AND th.USER_ID = TRANSACTIONS_DETAIL.USER_ID)
            WHEN ? THEN (AMOUNT * TAX_RATE + 50) / 100
            WHEN ? THEN (AMOUNT * TAX_RATE + 99) / 100
            ELSE AMOUNT * TAX_RATE / 100
        END
    END,
    AMOUNT_INCLUDING_TAX = AMOUNT + CASE
        WHEN COALESCE(TAX_AMOUNT, 0) > 0 OR TAX_RATE <= 0 THEN COALESCE(TAX_AMOUNT, 0)
        ELSE CASE (SELECT th.TAX_ROUNDING_TYPE FROM TRANSACTIONS_HEADER th
                   WHERE th.TRANSACTION_ID = TRANSACTIONS_DETAIL.TRANSACTION_ID
                     AND th.USER_ID = TRANSACTIONS_DETAIL.USER_ID)
            WHEN ? THEN (AMOUNT * TAX_RATE + 50) / 100
            WHEN ? THEN (AMOUNT * TAX_RATE + 99) / 100
            ELSE AMOUNT * TAX_RATE / 100
        END
    END
WHERE AMOUNT_INCLUDING_TAX IS NULL
   OR (AMOUNT_INCLUDING_TAX = 0 AND AMOUNT > 0)
"#;

/// Read just the columns needed to recompute a transaction's TOTAL_AMOUNT
/// from its details. Used by the auto-recalculation path; does not need to
/// hydrate the full TransactionHeader struct.
pub const TRANSACTION_HEADER_GET_TAX_SETTINGS: &str = r#"
SELECT TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE
FROM TRANSACTIONS_HEADER
WHERE TRANSACTION_ID = ? AND USER_ID = ?
"#;

/// Cheap existence + ownership check used before inserting a
/// TRANSACTIONS_DETAIL row. The FK on TRANSACTIONS_DETAIL.TRANSACTION_ID
/// only enforces "some header exists" — it does not check that the
/// header belongs to the caller. Without this SELECT, a request that
/// bypasses the frontend (e.g. a direct `invoke` with another user's
/// transaction_id) would attach one user's detail to another user's
/// header.
/// The header's category1, scoped to its owner; no row when the transaction
/// is missing or belongs to someone else. Binds: (transaction_id, user_id).
pub const TRANSACTION_HEADER_CATEGORY1_FOR_USER: &str = r#"
SELECT CATEGORY1_CODE
FROM TRANSACTIONS_HEADER
WHERE TRANSACTION_ID = ? AND USER_ID = ?
"#;

/// Update only TOTAL_AMOUNT (and the audit timestamp). Used when the header
/// total is recalculated from details after a detail edit, without touching
/// any of the other header fields the user just edited.
pub const TRANSACTION_HEADER_UPDATE_TOTAL_ONLY: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET TOTAL_AMOUNT = ?, UPDATE_DT = datetime('now')
WHERE TRANSACTION_ID = ? AND USER_ID = ?
"#;

/// Update only the tax-rounding and tax-included-type columns. Used by the
/// bulk recalculation flow when a different (rounding, included) pattern matches the
/// user-entered TOTAL_AMOUNT — we adopt the matching pattern so future
/// recalculations stay in agreement, but we leave TOTAL_AMOUNT alone.
/// Bulk-recalculation rollback (latent-audit M9): restore one header's total and
/// tax settings, but only while it still holds the values the recalculation wrote —
/// a header edited since then keeps the edit.
/// Binds: (before total, before rounding, before included, transaction_id,
/// user_id, after total, after rounding, after included).
/// The change journal of one bulk recalculation, written in its
/// transaction. Table: `RECALCULATION_JOURNALS` in `dbaccess.sql`.
pub const TRANSACTION_INSERT_RECALCULATION_JOURNAL: &str =
    "INSERT INTO RECALCULATION_JOURNALS (BACKUP_NAME, USER_ID, JOURNAL) VALUES (?, ?, ?)";

pub const TRANSACTION_GET_RECALCULATION_JOURNAL: &str =
    "SELECT JOURNAL FROM RECALCULATION_JOURNALS WHERE BACKUP_NAME = ? AND USER_ID = ?";

pub const TRANSACTION_HEADER_REVERT_RECALCULATION: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET TOTAL_AMOUNT = ?, TAX_ROUNDING_TYPE = ?, TAX_INCLUDED_TYPE = ?,
    UPDATE_DT = datetime('now')
WHERE TRANSACTION_ID = ? AND USER_ID = ?
  AND TOTAL_AMOUNT = ? AND TAX_ROUNDING_TYPE = ? AND TAX_INCLUDED_TYPE = ?
  -- A cancelled pair keeps equal totals: its amount is never reverted.
  AND NOT EXISTS (SELECT 1 FROM TRANSACTION_CANCELLATIONS tc
                  WHERE tc.EXPENSE_TRANSACTION_ID = TRANSACTIONS_HEADER.TRANSACTION_ID
                     OR tc.REFUND_TRANSACTION_ID = TRANSACTIONS_HEADER.TRANSACTION_ID)
"#;

pub const TRANSACTION_HEADER_UPDATE_TAX_SETTINGS_ONLY: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET TAX_ROUNDING_TYPE = ?, TAX_INCLUDED_TYPE = ?, UPDATE_DT = datetime('now')
WHERE TRANSACTION_ID = ? AND USER_ID = ?
"#;

pub const TRANSACTION_HEADER_CONFIRM_SCHEDULED: &str = r#"
UPDATE TRANSACTIONS_HEADER
SET IS_SCHEDULED = 0, UPDATE_DT = datetime('now')
WHERE TRANSACTION_ID = ? AND USER_ID = ? AND IS_SCHEDULED = 1
"#;

// ============================================================================
// Transaction Detail Queries
// ============================================================================

/// Read the minimal set of columns that drive `calculate_recommended_total`:
/// pre-tax AMOUNT, the optional tax-included counterpart, and the per-detail
/// tax rate. Scoped by USER_ID so callers can rely on session isolation.
pub const TRANSACTION_DETAIL_GET_FOR_RECALCULATION: &str = r#"
SELECT AMOUNT, AMOUNT_INCLUDING_TAX, TAX_RATE
FROM TRANSACTIONS_DETAIL
WHERE TRANSACTION_ID = ? AND USER_ID = ?
"#;

/// PR12 (Fable-5 #32): every detail row for a user in one SELECT,
/// consumed by `recalculate_all_transaction_totals` after grouping by
/// `TRANSACTION_ID` in Rust. Prior shape ran the single-transaction
/// query above once per header (N+1); this version replaces the whole
/// loop's fetch with a single scan. The DETAIL_ID tie-breaker in ORDER
/// BY is inherited from the schema so callers get the same in-detail
/// order as the older per-transaction query.
pub const TRANSACTION_DETAIL_GET_ALL_FOR_USER_RECALCULATION: &str = r#"
SELECT TRANSACTION_ID, AMOUNT, AMOUNT_INCLUDING_TAX, TAX_RATE
FROM TRANSACTIONS_DETAIL
WHERE USER_ID = ?
ORDER BY TRANSACTION_ID, DETAIL_ID
"#;

// ============================================================================
// Transaction Cancellation Queries
// ============================================================================
// A cancelled EXPENSE and the INCOME that refunds it in full form a pair in
// TRANSACTION_CANCELLATIONS (see res/sql/dbaccess.sql).

/// Record a pair. Binds: (user_id, expense transaction id, refund transaction id).
pub const TRANSACTION_CANCELLATION_INSERT: &str = r#"
INSERT INTO TRANSACTION_CANCELLATIONS (USER_ID, EXPENSE_TRANSACTION_ID, REFUND_TRANSACTION_ID)
VALUES (?, ?, ?)
"#;

/// The pair a transaction belongs to, on either side.
/// Binds: (user_id, transaction_id, transaction_id).
pub const TRANSACTION_CANCELLATION_FIND_BY_TRANSACTION: &str = r#"
SELECT EXPENSE_TRANSACTION_ID, REFUND_TRANSACTION_ID
FROM TRANSACTION_CANCELLATIONS
WHERE USER_ID = ? AND (EXPENSE_TRANSACTION_ID = ? OR REFUND_TRANSACTION_ID = ?)
"#;

/// Every transaction id in a pair for the user (both sides).
/// Binds: (user_id, user_id).
pub const TRANSACTION_CANCELLATION_IDS_FOR_USER: &str = r#"
SELECT EXPENSE_TRANSACTION_ID AS TRANSACTION_ID FROM TRANSACTION_CANCELLATIONS WHERE USER_ID = ?
UNION ALL
SELECT REFUND_TRANSACTION_ID AS TRANSACTION_ID FROM TRANSACTION_CANCELLATIONS WHERE USER_ID = ?
"#;

/// Aggregation filter on `th` (TRANSACTIONS_HEADER): leave out both rows of
/// every cancelled pair. Applied in WHERE so a pair drops out row by row,
/// and the count and the amounts of a group always shrink together.
pub const AGGREGATION_EXCLUDE_CANCELLED: &str = "NOT EXISTS (SELECT tc.CANCELLATION_ID FROM TRANSACTION_CANCELLATIONS tc \
WHERE tc.EXPENSE_TRANSACTION_ID = th.TRANSACTION_ID OR tc.REFUND_TRANSACTION_ID = th.TRANSACTION_ID)";

// ============================================================================
// Memo Queries
// ============================================================================

pub const MEMO_INSERT: &str = r#"
INSERT INTO MEMOS (USER_ID, MEMO_TEXT, ENTRY_DT)
VALUES (?, ?, datetime('now'))
"#;

pub const MEMO_UPDATE: &str = r#"
UPDATE MEMOS
SET MEMO_TEXT = ?, UPDATE_DT = datetime('now')
WHERE MEMO_ID = ?
"#;

pub const MEMO_FIND_BY_TEXT: &str = r#"
SELECT MEMO_ID, MEMO_TEXT, ENTRY_DT, UPDATE_DT
FROM MEMOS
WHERE USER_ID = ? AND MEMO_TEXT = ?
LIMIT 1
"#;

pub const MEMO_DELETE: &str = r#"
DELETE FROM MEMOS WHERE MEMO_ID = ?
"#;

pub const MEMO_COUNT_USAGE: &str = r#"
SELECT
  (SELECT COUNT(*) FROM TRANSACTIONS_HEADER WHERE MEMO_ID = ?)
  + (SELECT COUNT(*) FROM TRANSACTIONS_DETAIL WHERE MEMO_ID = ?)
  + (SELECT COUNT(*) FROM RECURRING_RULES WHERE MEMO_ID = ?)
  + (SELECT COUNT(*) FROM RECURRING_RULE_DETAILS WHERE MEMO_ID = ?)
  AS usage_count
"#;

// ============================================================================
// Shop Service Queries
// ============================================================================

pub const SHOP_GET_ALL: &str = r#"
SELECT SHOP_ID, USER_ID, SHOP_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM SHOPS
WHERE USER_ID = ? AND IS_DISABLED = 0
ORDER BY DISPLAY_ORDER, SHOP_NAME
"#;

pub const SHOP_GET_ALL_INCLUDING_DISABLED: &str = r#"
SELECT SHOP_ID, USER_ID, SHOP_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM SHOPS
WHERE USER_ID = ?
ORDER BY DISPLAY_ORDER, SHOP_NAME
"#;

pub const SHOP_GET_BY_ID: &str = r#"
SELECT SHOP_ID, USER_ID, SHOP_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM SHOPS
WHERE USER_ID = ? AND SHOP_ID = ?
"#;

pub const SHOP_GET_NEXT_DISPLAY_ORDER: &str = r#"
SELECT COALESCE(MAX(DISPLAY_ORDER), 0) + 1
FROM SHOPS
WHERE USER_ID = ?
"#;

pub const SHOP_INSERT: &str = r#"
INSERT INTO SHOPS (USER_ID, SHOP_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, datetime('now'))
"#;

/// Adding a name held by a disabled shop reuses that row instead of
/// inserting (latent-audit H6): UNIQUE(USER_ID, SHOP_NAME) covers disabled
/// rows too, so a plain INSERT would fail. Transactions that name the shop
/// keep pointing at the same row.
/// Binds: (is_disabled, memo, display_order, user_id, shop_name).
pub const SHOP_REVIVE_DISABLED_BY_NAME: &str = r#"
UPDATE SHOPS
SET IS_DISABLED = ?, MEMO = ?, DISPLAY_ORDER = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND SHOP_NAME = ? AND IS_DISABLED = 1
"#;

pub const SHOP_UPDATE: &str = r#"
UPDATE SHOPS
SET SHOP_NAME = ?, MEMO = ?, DISPLAY_ORDER = ?, IS_DISABLED = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND SHOP_ID = ?
"#;

/// Physical delete; only run after SHOP_CHECK_IN_USE finds no reference
/// (latent-audit M7).
pub const SHOP_DELETE: &str = r#"
DELETE FROM SHOPS
WHERE USER_ID = ? AND SHOP_ID = ?
"#;

/// Delete-lock guard: does any transaction or recurring rule still name
/// this shop? Binds: (user_id, shop_id, user_id, shop_id).
pub const SHOP_CHECK_IN_USE: &str = r#"
SELECT EXISTS(
    SELECT 1 FROM TRANSACTIONS_HEADER
    WHERE USER_ID = ? AND SHOP_ID = ?
    UNION ALL
    SELECT 1 FROM RECURRING_RULES
    WHERE USER_ID = ? AND SHOP_ID = ?
)
"#;

pub const SHOP_CHECK_DUPLICATE_FOR_ADD: &str = r#"
SELECT COUNT(*) as count
FROM SHOPS
WHERE USER_ID = ? AND SHOP_NAME = ? AND IS_DISABLED = 0
"#;

/// Counts disabled rows too: UNIQUE(USER_ID, SHOP_NAME) covers them, so
/// renaming onto a disabled shop's name must surface as duplicate_name
/// rather than a raw constraint error (latent-audit H6).
pub const SHOP_CHECK_DUPLICATE_FOR_UPDATE: &str = r#"
SELECT COUNT(*) as count
FROM SHOPS
WHERE USER_ID = ? AND SHOP_NAME = ? AND SHOP_ID != ?
"#;

// ============================================================================
// Manufacturer Service Queries
// ============================================================================

pub const MANUFACTURER_GET_ALL: &str = r#"
SELECT MANUFACTURER_ID, USER_ID, MANUFACTURER_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM MANUFACTURERS
WHERE USER_ID = ? AND IS_DISABLED = 0
ORDER BY DISPLAY_ORDER, MANUFACTURER_NAME
"#;

pub const MANUFACTURER_GET_ALL_INCLUDING_DISABLED: &str = r#"
SELECT MANUFACTURER_ID, USER_ID, MANUFACTURER_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM MANUFACTURERS
WHERE USER_ID = ?
ORDER BY DISPLAY_ORDER, MANUFACTURER_NAME
"#;

pub const MANUFACTURER_GET_BY_ID: &str = r#"
SELECT MANUFACTURER_ID, USER_ID, MANUFACTURER_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT, UPDATE_DT
FROM MANUFACTURERS
WHERE USER_ID = ? AND MANUFACTURER_ID = ?
"#;

pub const MANUFACTURER_GET_NEXT_DISPLAY_ORDER: &str = r#"
SELECT COALESCE(MAX(DISPLAY_ORDER), 0) + 1
FROM MANUFACTURERS
WHERE USER_ID = ?
"#;

pub const MANUFACTURER_INSERT: &str = r#"
INSERT INTO MANUFACTURERS (USER_ID, MANUFACTURER_NAME, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, datetime('now'))
"#;

/// Adding a name held by a disabled / logically deleted manufacturer reuses
/// that row instead of inserting (latent-audit M6, same as shops / H6):
/// UNIQUE(USER_ID, MANUFACTURER_NAME) covers disabled rows too.
/// Binds: (is_disabled, memo, display_order, user_id, manufacturer_name).
pub const MANUFACTURER_REVIVE_DISABLED_BY_NAME: &str = r#"
UPDATE MANUFACTURERS
SET IS_DISABLED = ?, MEMO = ?, DISPLAY_ORDER = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND MANUFACTURER_NAME = ? AND IS_DISABLED = 1
"#;

pub const MANUFACTURER_UPDATE: &str = r#"
UPDATE MANUFACTURERS
SET MANUFACTURER_NAME = ?, MEMO = ?, DISPLAY_ORDER = ?, IS_DISABLED = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND MANUFACTURER_ID = ?
"#;

/// Physical delete; only run after MANUFACTURER_CHECK_IN_USE finds no
/// reference (latent-audit M7).
pub const MANUFACTURER_DELETE: &str = r#"
DELETE FROM MANUFACTURERS
WHERE USER_ID = ? AND MANUFACTURER_ID = ?
"#;

/// Delete-lock guard: does any product (active OR disabled) still name
/// this manufacturer? A disabled product row keeps the FK link and would
/// silently be orphaned to NULL by the ON DELETE SET NULL on physical
/// removal — a logical delete leaves the manufacturer's IS_DISABLED=1
/// row referenced by a disabled product's MANUFACTURER_ID, which the
/// products screen still surfaces via "Show disabled". Blocking here
/// keeps that consistent. Binds: (user_id, manufacturer_id).
pub const MANUFACTURER_CHECK_IN_USE: &str = r#"
SELECT EXISTS(
    SELECT 1 FROM PRODUCTS
    WHERE USER_ID = ? AND MANUFACTURER_ID = ?
)
"#;

pub const MANUFACTURER_CHECK_DUPLICATE_FOR_ADD: &str = r#"
SELECT COUNT(*) as count
FROM MANUFACTURERS
WHERE USER_ID = ? AND MANUFACTURER_NAME = ? AND IS_DISABLED = 0
"#;

/// Counts disabled / logically deleted rows too: UNIQUE(USER_ID, MANUFACTURER_NAME)
/// covers them, so renaming onto such a row's name must surface as
/// duplicate_name rather than a raw constraint error (latent-audit M6).
pub const MANUFACTURER_CHECK_DUPLICATE_FOR_UPDATE: &str = r#"
SELECT COUNT(*) as count
FROM MANUFACTURERS
WHERE USER_ID = ? AND MANUFACTURER_NAME = ? AND MANUFACTURER_ID != ?
"#;

// ============================================================================
// Product Service Queries
// ============================================================================

// The JOIN on MANUFACTURER_ID additionally requires the manufacturer to
// belong to the same user as the product. Without `m.USER_ID = p.USER_ID`,
// a product row whose MANUFACTURER_ID happens to collide with another
// user's manufacturer_id (perfectly possible — the pool is
// AUTOINCREMENT per table, not per user) would display *that other
// user's* manufacturer name. Mirrors the scoping already in
// TRANSACTION_DETAIL_GET_WITH_INFO. Fable-5 review #13.
pub const PRODUCT_GET_ALL: &str = r#"
SELECT p.PRODUCT_ID, p.USER_ID, p.PRODUCT_NAME,
       p.MANUFACTURER_ID, m.MANUFACTURER_NAME,
       p.MEMO, p.DISPLAY_ORDER, p.IS_DISABLED, p.ENTRY_DT, p.UPDATE_DT
FROM PRODUCTS p
LEFT JOIN MANUFACTURERS m
    ON p.MANUFACTURER_ID = m.MANUFACTURER_ID
   AND m.USER_ID = p.USER_ID
WHERE p.USER_ID = ? AND p.IS_DISABLED = 0
ORDER BY p.DISPLAY_ORDER, p.PRODUCT_NAME
"#;

pub const PRODUCT_GET_ALL_INCLUDING_DISABLED: &str = r#"
SELECT p.PRODUCT_ID, p.USER_ID, p.PRODUCT_NAME,
       p.MANUFACTURER_ID, m.MANUFACTURER_NAME,
       p.MEMO, p.DISPLAY_ORDER, p.IS_DISABLED, p.ENTRY_DT, p.UPDATE_DT
FROM PRODUCTS p
LEFT JOIN MANUFACTURERS m
    ON p.MANUFACTURER_ID = m.MANUFACTURER_ID
   AND m.USER_ID = p.USER_ID
WHERE p.USER_ID = ?
ORDER BY p.DISPLAY_ORDER, p.PRODUCT_NAME
"#;

pub const PRODUCT_GET_BY_ID: &str = r#"
SELECT p.PRODUCT_ID, p.USER_ID, p.PRODUCT_NAME,
       p.MANUFACTURER_ID, m.MANUFACTURER_NAME,
       p.MEMO, p.DISPLAY_ORDER, p.IS_DISABLED, p.ENTRY_DT, p.UPDATE_DT
FROM PRODUCTS p
LEFT JOIN MANUFACTURERS m
    ON p.MANUFACTURER_ID = m.MANUFACTURER_ID
   AND m.USER_ID = p.USER_ID
WHERE p.USER_ID = ? AND p.PRODUCT_ID = ?
"#;

pub const PRODUCT_GET_NEXT_DISPLAY_ORDER: &str = r#"
SELECT COALESCE(MAX(DISPLAY_ORDER), 0) + 1
FROM PRODUCTS
WHERE USER_ID = ?
"#;

pub const PRODUCT_INSERT: &str = r#"
INSERT INTO PRODUCTS (USER_ID, PRODUCT_NAME, MANUFACTURER_ID, MEMO, DISPLAY_ORDER, IS_DISABLED, ENTRY_DT)
VALUES (?, ?, ?, ?, ?, ?, datetime('now'))
"#;

/// Adding a name held by a disabled / logically deleted product reuses that
/// row instead of inserting (latent-audit M6, same as shops / H6):
/// UNIQUE(USER_ID, PRODUCT_NAME) covers disabled rows too. Existing detail
/// rows keep pointing at the same PRODUCT_ID.
/// Binds: (is_disabled, manufacturer_id, memo, display_order, user_id,
/// product_name).
pub const PRODUCT_REVIVE_DISABLED_BY_NAME: &str = r#"
UPDATE PRODUCTS
SET IS_DISABLED = ?, MANUFACTURER_ID = ?, MEMO = ?, DISPLAY_ORDER = ?,
    UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND PRODUCT_NAME = ? AND IS_DISABLED = 1
"#;

pub const PRODUCT_UPDATE: &str = r#"
UPDATE PRODUCTS
SET PRODUCT_NAME = ?, MANUFACTURER_ID = ?, MEMO = ?, DISPLAY_ORDER = ?, IS_DISABLED = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND PRODUCT_ID = ?
"#;

/// Physical delete; only run after PRODUCT_CHECK_IN_USE finds no reference
/// (latent-audit M7).
pub const PRODUCT_DELETE: &str = r#"
DELETE FROM PRODUCTS
WHERE USER_ID = ? AND PRODUCT_ID = ?
"#;

/// Delete-lock guard: does any transaction detail still name this
/// product? TRANSACTIONS_DETAIL has no USER_ID column so scoping runs
/// through TRANSACTIONS_HEADER. Detail rows from IS_DISABLED=1
/// transactions still count — the history reads them and the product
/// handle must not be recycled while any history references it.
/// Binds: (user_id, product_id).
pub const PRODUCT_CHECK_IN_USE: &str = r#"
SELECT EXISTS(
    SELECT 1
    FROM TRANSACTIONS_DETAIL td
    JOIN TRANSACTIONS_HEADER th ON td.TRANSACTION_ID = th.TRANSACTION_ID
    WHERE th.USER_ID = ? AND td.PRODUCT_ID = ?
)
"#;

pub const PRODUCT_CHECK_DUPLICATE_FOR_ADD: &str = r#"
SELECT COUNT(*) as count
FROM PRODUCTS
WHERE USER_ID = ? AND PRODUCT_NAME = ? AND IS_DISABLED = 0
"#;

/// Counts disabled / logically deleted rows too: UNIQUE(USER_ID, PRODUCT_NAME)
/// covers them, so renaming onto such a row's name must surface as
/// duplicate_name rather than a raw constraint error (latent-audit M6).
pub const PRODUCT_CHECK_DUPLICATE_FOR_UPDATE: &str = r#"
SELECT COUNT(*) as count
FROM PRODUCTS
WHERE USER_ID = ? AND PRODUCT_NAME = ? AND PRODUCT_ID != ?
"#;

// Autocomplete lookup for transaction detail entry (v2.6.0 master integration).
// Substring (LIKE %?%) match on PRODUCT_NAME, scoped to the user's enabled
// products, joined with the manufacturer for the "商品名 (メーカー名)"
// dropdown label. An empty query matches every product, so the list can be
// shown as soon as the field gets focus. Ranking: products used in details of
// the selected category (category1 from the header, category2, and category3
// when given) first, then other used products, both by their latest
// TRANSACTION_DATE; never-used products last, by name. Capped at 20 rows.
// A detail is a use of a product when it is linked to it (PRODUCT_ID), or,
// when it has no link, when its ITEM_NAME equals the product name exactly, so
// details typed by hand before the product master was used count too.
// Binds: (category1, category2, category3, category3, user_id, user_id, pattern).
pub const PRODUCT_SEARCH_BY_NAME: &str = r#"
WITH USAGE AS (
    SELECT up.PRODUCT_ID,
           MAX(h.TRANSACTION_DATE) AS LAST_USED,
           MAX(CASE
                   WHEN h.CATEGORY1_CODE = ?
                    AND d.CATEGORY2_CODE = ?
                    AND (? IS NULL OR d.CATEGORY3_CODE = ?)
                   THEN h.TRANSACTION_DATE
               END) AS LAST_USED_IN_CATEGORY
    FROM PRODUCTS up
    JOIN TRANSACTIONS_DETAIL d
      ON d.PRODUCT_ID = up.PRODUCT_ID
      OR (d.PRODUCT_ID IS NULL AND d.ITEM_NAME = up.PRODUCT_NAME)
    JOIN TRANSACTIONS_HEADER h
      ON h.TRANSACTION_ID = d.TRANSACTION_ID
     AND h.USER_ID = up.USER_ID
    WHERE up.USER_ID = ?
    GROUP BY up.PRODUCT_ID
)
SELECT p.PRODUCT_ID, p.USER_ID, p.PRODUCT_NAME,
       p.MANUFACTURER_ID, m.MANUFACTURER_NAME,
       p.MEMO, p.DISPLAY_ORDER, p.IS_DISABLED, p.ENTRY_DT, p.UPDATE_DT
FROM PRODUCTS p
LEFT JOIN MANUFACTURERS m
    ON p.MANUFACTURER_ID = m.MANUFACTURER_ID
   AND m.USER_ID = p.USER_ID
LEFT JOIN USAGE u ON u.PRODUCT_ID = p.PRODUCT_ID
WHERE p.USER_ID = ? AND p.IS_DISABLED = 0 AND p.PRODUCT_NAME LIKE ? ESCAPE '\'
ORDER BY CASE
             WHEN u.LAST_USED_IN_CATEGORY IS NOT NULL THEN 0
             WHEN u.LAST_USED IS NOT NULL THEN 1
             ELSE 2
         END,
         COALESCE(u.LAST_USED_IN_CATEGORY, u.LAST_USED) DESC,
         p.PRODUCT_NAME
LIMIT 20
"#;

/// Cheap existence + ownership check for MANUFACTURERS. Used before
/// binding `manufacturer_id` into `PRODUCT_INSERT` / `PRODUCT_UPDATE` so
/// a request from user B cannot attach one of B's products to a
/// manufacturer_id that belongs to user A. See Fable-5 review #13.
/// Ownership guards for the SHOP_ID / PRODUCT_ID a transaction header,
/// detail or recurring rule references (latent-audit L2): the FKs only check
/// that some row exists, not that it belongs to the user.
/// Binds: (shop_id | product_id, user_id).
pub const SHOP_EXISTS_FOR_USER: &str = r#"
SELECT 1
FROM SHOPS
WHERE SHOP_ID = ? AND USER_ID = ?
LIMIT 1
"#;

pub const PRODUCT_EXISTS_FOR_USER: &str = r#"
SELECT 1
FROM PRODUCTS
WHERE PRODUCT_ID = ? AND USER_ID = ?
LIMIT 1
"#;

pub const MANUFACTURER_EXISTS_FOR_USER: &str = r#"
SELECT 1
FROM MANUFACTURERS
WHERE MANUFACTURER_ID = ? AND USER_ID = ?
LIMIT 1
"#;

// ============================================================================
// Test Queries - Shop
// ============================================================================

#[cfg(test)]
pub const TEST_SHOP_CREATE_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS SHOPS (
    SHOP_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_NAME TEXT NOT NULL,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID)
)
"#;

// ============================================================================
// Test Queries - Manufacturer
// ============================================================================

#[cfg(test)]
pub const TEST_MANUFACTURER_CREATE_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS MANUFACTURERS (
    MANUFACTURER_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    MANUFACTURER_NAME TEXT NOT NULL,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    UNIQUE(USER_ID, MANUFACTURER_NAME)
)
"#;

// ============================================================================
// Test Queries - Product
// ============================================================================

#[cfg(test)]
pub const TEST_PRODUCT_CREATE_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS PRODUCTS (
    PRODUCT_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    PRODUCT_NAME TEXT NOT NULL,
    MANUFACTURER_ID INTEGER,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (MANUFACTURER_ID) REFERENCES MANUFACTURERS(MANUFACTURER_ID) ON DELETE SET NULL,
    UNIQUE(USER_ID, PRODUCT_NAME)
)
"#;

// ============================================================================
// Test Queries - Delete-lock reference tables
// ----------------------------------------------------------------------------
// Reference tables needed by the master-delete-lock tests. The
// TRANSACTIONS_HEADER minimal is `TEST_TRANSACTION_CREATE_HEADER_TABLE`
// above (both this file and the aggregation tests use it via IF NOT
// EXISTS). RECURRING_RULES and TRANSACTIONS_DETAIL get their own
// stripped-down definitions so the master-service tests do not have to
// spin up CATEGORY1 + MEMOS + PRODUCTS just to insert one reference row.
// FOREIGN KEYs deliberately omitted.
// ============================================================================
#[cfg(test)]
pub const TEST_CREATE_RECURRING_RULES_MINIMAL: &str = r#"
CREATE TABLE IF NOT EXISTS RECURRING_RULES (
    RULE_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_ID INTEGER,
    FROM_ACCOUNT_CODE VARCHAR(50),
    TO_ACCOUNT_CODE VARCHAR(50)
)
"#;

#[cfg(test)]
pub const TEST_CREATE_TRANSACTIONS_DETAIL_MINIMAL: &str = r#"
CREATE TABLE IF NOT EXISTS TRANSACTIONS_DETAIL (
    DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TRANSACTION_ID INTEGER NOT NULL,
    PRODUCT_ID INTEGER
)
"#;

/// Insert one TRANSACTIONS_HEADER row for shop delete-lock tests. Binds
/// `(user_id, shop_id)`; the required NOT NULL columns
/// (CATEGORY1_CODE / FROM_ACCOUNT_CODE / TO_ACCOUNT_CODE /
/// TRANSACTION_DATE / TOTAL_AMOUNT) get harmless literals — the guard
/// only reads USER_ID and SHOP_ID.
#[cfg(test)]
pub const TEST_INSERT_TRANSACTIONS_HEADER_SHOP_REF: &str = r#"
INSERT INTO TRANSACTIONS_HEADER
    (USER_ID, SHOP_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, TOTAL_AMOUNT)
VALUES (?, ?, 'EXPENSE', 'CASH', 'CASH', '2026-01-01', 0)
"#;

#[cfg(test)]
pub const TEST_INSERT_RECURRING_RULES_SHOP_REF: &str = r#"
INSERT INTO RECURRING_RULES (USER_ID, SHOP_ID, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE)
VALUES (?, ?, 'CASH', 'CASH')
"#;

/// Insert one TRANSACTIONS_HEADER row for account delete-lock tests.
/// Binds `(user_id, from_account_code, to_account_code)`.
#[cfg(test)]
pub const TEST_INSERT_TRANSACTIONS_HEADER_ACCOUNT_REF: &str = r#"
INSERT INTO TRANSACTIONS_HEADER
    (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, TOTAL_AMOUNT)
VALUES (?, 'EXPENSE', ?, ?, '2026-01-01', 0)
"#;

#[cfg(test)]
pub const TEST_INSERT_RECURRING_RULES_ACCOUNT_REF: &str = r#"
INSERT INTO RECURRING_RULES (USER_ID, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE)
VALUES (?, ?, ?)
"#;

/// Insert one TRANSACTIONS_HEADER row scoped to `user_id`, used to give
/// a TRANSACTIONS_DETAIL row a parent for product delete-lock tests.
/// Binds `(user_id)`.
#[cfg(test)]
pub const TEST_INSERT_TRANSACTIONS_HEADER_USER_ONLY: &str = r#"
INSERT INTO TRANSACTIONS_HEADER
    (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, TOTAL_AMOUNT)
VALUES (?, 'EXPENSE', 'CASH', 'CASH', '2026-01-01', 0)
"#;

#[cfg(test)]
pub const TEST_INSERT_TRANSACTIONS_DETAIL_PRODUCT_REF: &str = r#"
INSERT INTO TRANSACTIONS_DETAIL (TRANSACTION_ID, PRODUCT_ID)
VALUES (?, ?)
"#;

/// Product tests need the detail categories for the suggestion query, which
/// TEST_CREATE_TRANSACTIONS_DETAIL_MINIMAL leaves out. Only the columns the
/// product service reads are kept.
#[cfg(test)]
pub const TEST_CREATE_TRANSACTIONS_DETAIL_WITH_CATEGORY: &str = r#"
CREATE TABLE IF NOT EXISTS TRANSACTIONS_DETAIL (
    DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TRANSACTION_ID INTEGER NOT NULL,
    CATEGORY2_CODE VARCHAR(50),
    CATEGORY3_CODE VARCHAR(50),
    ITEM_NAME TEXT,
    PRODUCT_ID INTEGER
)
"#;

/// Binds `(user_id, category1_code, transaction_date)`.
#[cfg(test)]
pub const TEST_INSERT_TRANSACTIONS_HEADER_DATED: &str = r#"
INSERT INTO TRANSACTIONS_HEADER
    (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, TOTAL_AMOUNT)
VALUES (?, ?, 'CASH', 'CASH', ?, 0)
"#;

/// Binds `(transaction_id, category2_code, category3_code, item_name, product_id)`.
#[cfg(test)]
pub const TEST_INSERT_TRANSACTIONS_DETAIL_WITH_PRODUCT: &str = r#"
INSERT INTO TRANSACTIONS_DETAIL (TRANSACTION_ID, CATEGORY2_CODE, CATEGORY3_CODE, ITEM_NAME, PRODUCT_ID)
VALUES (?, ?, ?, ?, ?)
"#;

/// Insert one active PRODUCTS row that points at a manufacturer,
/// scoped to `user_id`. Binds `(user_id, product_name, manufacturer_id)`.
/// Used by the manufacturer delete-lock tests to build a reference.
#[cfg(test)]
pub const TEST_INSERT_PRODUCT_WITH_MANUFACTURER: &str = r#"
INSERT INTO PRODUCTS (USER_ID, PRODUCT_NAME, MANUFACTURER_ID, DISPLAY_ORDER)
VALUES (?, ?, ?, 0)
"#;

/// Same as `TEST_INSERT_PRODUCT_WITH_MANUFACTURER` but marks the row
/// IS_DISABLED=1. The manufacturer guard must still block delete when
/// only disabled products reference it — the FK link is preserved and
/// the products screen still surfaces the row under "Show disabled".
#[cfg(test)]
pub const TEST_INSERT_PRODUCT_WITH_MANUFACTURER_DISABLED: &str = r#"
INSERT INTO PRODUCTS (USER_ID, PRODUCT_NAME, MANUFACTURER_ID, DISPLAY_ORDER, IS_DISABLED)
VALUES (?, ?, ?, 0, 1)
"#;

// ============================================================================
// Transaction Detail Management Queries (with JOIN)
// ============================================================================

pub const TRANSACTION_HEADER_GET_WITH_INFO: &str = r#"
SELECT 
    h.TRANSACTION_ID,
    h.USER_ID,
    h.SHOP_ID,
    s.SHOP_NAME,
    h.TRANSACTION_DATE,
    h.CATEGORY1_CODE,
    h.FROM_ACCOUNT_CODE,
    h.TO_ACCOUNT_CODE,
    fa.ACCOUNT_NAME as FROM_ACCOUNT_NAME,
    ta.ACCOUNT_NAME as TO_ACCOUNT_NAME,
    h.TOTAL_AMOUNT,
    h.TAX_ROUNDING_TYPE,
    h.TAX_INCLUDED_TYPE,
    h.MEMO_ID,
    m.MEMO_TEXT,
    h.IS_DISABLED,
    h.IS_SCHEDULED,
    h.ENTRY_DT,
    h.UPDATE_DT,
    CASE
        WHEN tce.EXPENSE_TRANSACTION_ID IS NOT NULL THEN 'expense'
        WHEN tcr.REFUND_TRANSACTION_ID IS NOT NULL THEN 'refund'
    END as CANCEL_ROLE,
    COALESCE(ph_refund.TRANSACTION_DATE, ph_expense.TRANSACTION_DATE) as CANCEL_PARTNER_DATE
FROM TRANSACTIONS_HEADER h
LEFT JOIN TRANSACTION_CANCELLATIONS tce ON tce.EXPENSE_TRANSACTION_ID = h.TRANSACTION_ID
LEFT JOIN TRANSACTION_CANCELLATIONS tcr ON tcr.REFUND_TRANSACTION_ID = h.TRANSACTION_ID
LEFT JOIN TRANSACTIONS_HEADER ph_refund ON ph_refund.TRANSACTION_ID = tce.REFUND_TRANSACTION_ID
LEFT JOIN TRANSACTIONS_HEADER ph_expense ON ph_expense.TRANSACTION_ID = tcr.EXPENSE_TRANSACTION_ID
LEFT JOIN SHOPS s ON h.SHOP_ID = s.SHOP_ID AND h.USER_ID = s.USER_ID
LEFT JOIN ACCOUNTS fa ON h.FROM_ACCOUNT_CODE = fa.ACCOUNT_CODE AND h.USER_ID = fa.USER_ID
LEFT JOIN ACCOUNTS ta ON h.TO_ACCOUNT_CODE = ta.ACCOUNT_CODE AND h.USER_ID = ta.USER_ID
LEFT JOIN MEMOS m ON h.MEMO_ID = m.MEMO_ID
WHERE h.TRANSACTION_ID = ? AND h.USER_ID = ?
"#;

// Category names follow the display language and renames (CATEGORY*_I18N,
// falling back to the base name), latent-scan2 M3. Bind order: language x3,
// transaction id, user id.
pub const TRANSACTION_DETAIL_GET_WITH_INFO: &str = r#"
SELECT
    d.DETAIL_ID,
    d.TRANSACTION_ID,
    d.USER_ID,
    d.CATEGORY1_CODE,
    d.CATEGORY2_CODE,
    d.CATEGORY3_CODE,
    COALESCE(c1i.CATEGORY1_NAME_I18N, c1.CATEGORY1_NAME) as CATEGORY1_NAME,
    COALESCE(c2i.CATEGORY2_NAME_I18N, c2.CATEGORY2_NAME) as CATEGORY2_NAME,
    COALESCE(c3i.CATEGORY3_NAME_I18N, c3.CATEGORY3_NAME) as CATEGORY3_NAME,
    d.ITEM_NAME,
    d.AMOUNT,
    d.TAX_AMOUNT,
    d.TAX_RATE,
    d.AMOUNT_INCLUDING_TAX,
    d.PRODUCT_ID,
    p.PRODUCT_NAME,
    mf.MANUFACTURER_NAME,
    d.MEMO_ID,
    m.MEMO_TEXT,
    d.ENTRY_DT,
    d.UPDATE_DT
FROM TRANSACTIONS_DETAIL d
LEFT JOIN CATEGORY1 c1 ON d.CATEGORY1_CODE = c1.CATEGORY1_CODE AND d.USER_ID = c1.USER_ID
LEFT JOIN CATEGORY2 c2 ON d.CATEGORY1_CODE = c2.CATEGORY1_CODE
    AND d.CATEGORY2_CODE = c2.CATEGORY2_CODE AND d.USER_ID = c2.USER_ID
LEFT JOIN CATEGORY3 c3 ON d.CATEGORY1_CODE = c3.CATEGORY1_CODE
    AND d.CATEGORY2_CODE = c3.CATEGORY2_CODE
    AND d.CATEGORY3_CODE = c3.CATEGORY3_CODE AND d.USER_ID = c3.USER_ID
LEFT JOIN CATEGORY1_I18N c1i ON c1i.USER_ID = d.USER_ID
    AND c1i.CATEGORY1_CODE = d.CATEGORY1_CODE AND c1i.LANG_CODE = ?
LEFT JOIN CATEGORY2_I18N c2i ON c2i.USER_ID = d.USER_ID
    AND c2i.CATEGORY1_CODE = d.CATEGORY1_CODE
    AND c2i.CATEGORY2_CODE = d.CATEGORY2_CODE AND c2i.LANG_CODE = ?
LEFT JOIN CATEGORY3_I18N c3i ON c3i.USER_ID = d.USER_ID
    AND c3i.CATEGORY1_CODE = d.CATEGORY1_CODE
    AND c3i.CATEGORY2_CODE = d.CATEGORY2_CODE
    AND c3i.CATEGORY3_CODE = d.CATEGORY3_CODE AND c3i.LANG_CODE = ?
LEFT JOIN PRODUCTS p ON d.PRODUCT_ID = p.PRODUCT_ID AND p.USER_ID = d.USER_ID
LEFT JOIN MANUFACTURERS mf ON p.MANUFACTURER_ID = mf.MANUFACTURER_ID AND mf.USER_ID = d.USER_ID
LEFT JOIN MEMOS m ON d.MEMO_ID = m.MEMO_ID
WHERE d.TRANSACTION_ID = ? AND d.USER_ID = ?
ORDER BY d.DETAIL_ID
"#;

pub const TRANSACTION_DETAIL_INSERT_FULL: &str = r#"
INSERT INTO TRANSACTIONS_DETAIL (
    TRANSACTION_ID, USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE,
    ITEM_NAME, AMOUNT, TAX_AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX, PRODUCT_ID, MEMO_ID
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
"#;

pub const TRANSACTION_DETAIL_UPDATE_FULL: &str = r#"
UPDATE TRANSACTIONS_DETAIL SET
    CATEGORY1_CODE = ?,
    CATEGORY2_CODE = ?,
    CATEGORY3_CODE = ?,
    ITEM_NAME = ?,
    AMOUNT = ?,
    TAX_AMOUNT = ?,
    TAX_RATE = ?,
    AMOUNT_INCLUDING_TAX = ?,
    PRODUCT_ID = ?,
    MEMO_ID = ?,
    UPDATE_DT = datetime('now')
WHERE DETAIL_ID = ? AND USER_ID = ?
"#;

pub const TRANSACTION_DETAIL_GET_BY_ID: &str = r#"
SELECT DETAIL_ID, TRANSACTION_ID, USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE,
       ITEM_NAME, AMOUNT, TAX_AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX, PRODUCT_ID, MEMO_ID, ENTRY_DT, UPDATE_DT
FROM TRANSACTIONS_DETAIL
WHERE DETAIL_ID = ? AND USER_ID = ?
"#;

pub const TRANSACTION_DETAIL_DELETE_BY_ID: &str = r#"
DELETE FROM TRANSACTIONS_DETAIL
WHERE DETAIL_ID = ? AND USER_ID = ?
"#;

// ============================================================================
// Transaction Service Test Queries
// ============================================================================

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_USERS_TABLE: &str = r#"
CREATE TABLE USERS (
    USER_ID INTEGER PRIMARY KEY,
    NAME TEXT NOT NULL,
    PAW TEXT NOT NULL,
    ROLE INTEGER NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_INSERT_USER: &str = "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT) VALUES (2, 'testuser', 'hash', 1, datetime('now'))";

// Fable-5 #7 (CodeRabbit on #130): test-only SQL used by the
// `add_transaction_detail` memo-dedup / atomicity pins. Kept here as
// named constants so a rename or schema change fails in ONE place
// instead of leaving stale strings inside the test module — matches
// the "Never hardcode SQL in service code" rule.

/// List MEMO_ID for all details of a given transaction, in DETAIL_ID
/// order, filtering out NULLs. Used to confirm two adds land on the
/// same MEMO_ID.
#[cfg(test)]
pub const TEST_ADD_DETAIL_SELECT_MEMO_IDS_BY_TRANSACTION: &str =
    "SELECT MEMO_ID FROM TRANSACTIONS_DETAIL \
     WHERE TRANSACTION_ID = ? AND MEMO_ID IS NOT NULL ORDER BY DETAIL_ID";

/// Count MEMOS rows carrying the same (USER_ID, MEMO_TEXT). Used to
/// confirm the dedup fix does not create a duplicate row.
#[cfg(test)]
pub const TEST_ADD_DETAIL_COUNT_MEMOS_BY_TEXT: &str =
    "SELECT COUNT(*) FROM MEMOS WHERE USER_ID = ? AND MEMO_TEXT = ?";

/// Insert a MEMOS row and return the new MEMO_ID. Used by the
/// header-sharing pin to seed a header memo the add path should
/// reuse.
#[cfg(test)]
pub const TEST_ADD_DETAIL_INSERT_MEMO_RETURNING_ID: &str =
    "INSERT INTO MEMOS (USER_ID, MEMO_TEXT) VALUES (?, ?) RETURNING MEMO_ID";

/// Point a given header at a specific MEMO_ID.
#[cfg(test)]
pub const TEST_ADD_DETAIL_UPDATE_HEADER_MEMO_ID: &str =
    "UPDATE TRANSACTIONS_HEADER SET MEMO_ID = ? WHERE TRANSACTION_ID = ?";

/// Fetch the MEMO_ID a specific detail row references (nullable).
#[cfg(test)]
pub const TEST_ADD_DETAIL_SELECT_DETAIL_MEMO_ID: &str =
    "SELECT MEMO_ID FROM TRANSACTIONS_DETAIL WHERE DETAIL_ID = ?";

/// Count MEMOS rows carrying a specific text (any user). Used by the
/// rollback pin to confirm a failed add did not leak a MEMOS row.
#[cfg(test)]
pub const TEST_ADD_DETAIL_COUNT_MEMOS_ORPHAN: &str =
    "SELECT COUNT(*) FROM MEMOS WHERE MEMO_TEXT = ?";

// Fable-5 #6 (CodeRabbit on #131): test-only SQL used by the
// `save_transaction_header` rollback / dedup pins.

/// `BEFORE INSERT` trigger that fails the HEADER insert on a sentinel
/// `CATEGORY1_CODE`. Used by the rollback pin to drive a
/// deterministic failure INSIDE the tx after the MEMO row has been
/// written, so the pin can assert the MEMO insert rolls back too.
/// Kept as a `TEST_*` constant instead of an inline literal so a
/// future schema tweak fails in one place.
#[cfg(test)]
pub const TEST_SAVE_HEADER_INSTALL_ROLLBACK_TRIGGER: &str =
    "CREATE TRIGGER pin_reject_bad_header BEFORE INSERT ON TRANSACTIONS_HEADER \
     BEGIN \
         SELECT RAISE(FAIL, 'pin-test-rollback') \
         WHERE NEW.CATEGORY1_CODE = 'DOES_NOT_EXIST'; \
     END";

/// Fetch the MEMO_ID two specific headers reference (filtered to
/// non-NULL). Used by the header-dedup pin to confirm two saves
/// with the same memo text land on the same MEMOS row.
#[cfg(test)]
pub const TEST_SAVE_HEADER_SELECT_MEMO_IDS_BY_TRANSACTION_PAIR: &str =
    "SELECT MEMO_ID FROM TRANSACTIONS_HEADER \
     WHERE TRANSACTION_ID IN (?, ?) AND MEMO_ID IS NOT NULL ORDER BY TRANSACTION_ID";

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_MEMOS_TABLE: &str = r#"
CREATE TABLE MEMOS (
    MEMO_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    MEMO_TEXT TEXT NOT NULL,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID)
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_CATEGORY1_TABLE: &str = r#"
CREATE TABLE CATEGORY1 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    CATEGORY1_NAME TEXT NOT NULL,
    DISPLAY_ORDER INTEGER DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    PRIMARY KEY (USER_ID, CATEGORY1_CODE)
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_INSERT_CATEGORY1: &str = "INSERT INTO CATEGORY1 (USER_ID, CATEGORY1_CODE, CATEGORY1_NAME) VALUES (2, 'EXPENSE', '支出')";

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_ACCOUNTS_TABLE: &str = r#"
CREATE TABLE ACCOUNTS (
    ACCOUNT_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    ACCOUNT_CODE VARCHAR(50) NOT NULL,
    ACCOUNT_NAME TEXT NOT NULL,
    TEMPLATE_CODE VARCHAR(50) NOT NULL,
    INITIAL_BALANCE INTEGER DEFAULT 0,
    DISPLAY_ORDER INTEGER DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    UNIQUE(USER_ID, ACCOUNT_CODE)
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_INSERT_ACCOUNT_CASH: &str = "INSERT INTO ACCOUNTS (USER_ID, ACCOUNT_CODE, ACCOUNT_NAME, TEMPLATE_CODE) VALUES (2, 'CASH', '現金', 'CASH')";

#[cfg(test)]
pub const TEST_TRANSACTION_INSERT_ACCOUNT_BANK: &str = "INSERT INTO ACCOUNTS (USER_ID, ACCOUNT_CODE, ACCOUNT_NAME, TEMPLATE_CODE) VALUES (2, 'BANK', '銀行', 'BANK')";

// Puts a header back into the state of a row saved before the account check
// (#238), which the save path now refuses to write.
#[cfg(test)]
pub const TEST_TRANSACTION_HEADER_SET_ACCOUNTS: &str = "UPDATE TRANSACTIONS_HEADER SET FROM_ACCOUNT_CODE = ?, TO_ACCOUNT_CODE = ? WHERE TRANSACTION_ID = ?";

// IF NOT EXISTS so the master-delete-lock tests can also create this from
// their own setup_test_db without racing the balance-computation tests
// that create it inline.
#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_HEADER_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS TRANSACTIONS_HEADER (
    TRANSACTION_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_ID INTEGER,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    FROM_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TO_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TRANSACTION_DATE DATETIME NOT NULL,
    TOTAL_AMOUNT INTEGER NOT NULL,
    TAX_ROUNDING_TYPE INTEGER DEFAULT 0,
    TAX_INCLUDED_TYPE INTEGER DEFAULT 1 NOT NULL,
    MEMO_ID INTEGER,
    IS_DISABLED INTEGER DEFAULT 0,
    IS_SCHEDULED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME
)
"#;

// Pairs of a cancelled expense and its refund, for test schemas built by
// hand (the queries on headers read it). IF NOT EXISTS like the header table.
#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_RECALCULATION_JOURNALS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS RECALCULATION_JOURNALS (
    BACKUP_NAME TEXT PRIMARY KEY,
    USER_ID INTEGER NOT NULL,
    JOURNAL TEXT NOT NULL,
    ENTRY_DT DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE
)
"#;

pub const TEST_TRANSACTION_CREATE_CANCELLATIONS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS TRANSACTION_CANCELLATIONS (
    CANCELLATION_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    EXPENSE_TRANSACTION_ID INTEGER NOT NULL UNIQUE,
    REFUND_TRANSACTION_ID INTEGER NOT NULL UNIQUE,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (EXPENSE_TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    FOREIGN KEY (REFUND_TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_SHOPS_TABLE: &str = r#"
CREATE TABLE SHOPS (
    SHOP_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_NAME TEXT NOT NULL,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_CATEGORY2_TABLE: &str = r#"
CREATE TABLE CATEGORY2 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    CATEGORY2_NAME VARCHAR(128) NOT NULL,
    IS_DISABLED INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE) ON DELETE CASCADE
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_CATEGORY3_TABLE: &str = r#"
CREATE TABLE CATEGORY3 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    CATEGORY3_CODE VARCHAR(64) NOT NULL,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    CATEGORY3_NAME VARCHAR(128) NOT NULL,
    IS_DISABLED INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) REFERENCES CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) ON DELETE CASCADE
)
"#;

// Category name tables joined by TRANSACTION_LIST_BASE and
// TRANSACTION_DETAIL_GET_WITH_INFO (latent-scan2 M3 / M8). Same columns as
// res/sql/dbaccess.sql; tests leave them empty unless they check names.
#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_CATEGORY1_I18N_TABLE: &str = r#"
CREATE TABLE CATEGORY1_I18N (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    LANG_CODE VARCHAR(10) NOT NULL,
    CATEGORY1_NAME_I18N VARCHAR(256) NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, LANG_CODE)
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_CATEGORY2_I18N_TABLE: &str = r#"
CREATE TABLE CATEGORY2_I18N (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    LANG_CODE VARCHAR(10) NOT NULL,
    CATEGORY2_NAME_I18N VARCHAR(256) NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, LANG_CODE)
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_CATEGORY3_I18N_TABLE: &str = r#"
CREATE TABLE CATEGORY3_I18N (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    CATEGORY3_CODE VARCHAR(64) NOT NULL,
    LANG_CODE VARCHAR(10) NOT NULL,
    CATEGORY3_NAME_I18N VARCHAR(256) NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, LANG_CODE)
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_CREATE_DETAIL_TABLE: &str = r#"
CREATE TABLE TRANSACTIONS_DETAIL (
    DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TRANSACTION_ID INTEGER NOT NULL,
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    CATEGORY2_CODE VARCHAR(50),
    CATEGORY3_CODE VARCHAR(50),
    ITEM_NAME TEXT NOT NULL,
    AMOUNT INTEGER NOT NULL,
    TAX_AMOUNT INTEGER DEFAULT 0,
    TAX_RATE INTEGER DEFAULT 8,
    AMOUNT_INCLUDING_TAX INTEGER,
    PRODUCT_ID INTEGER,
    MEMO_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    -- Fable-5 #7 (CodeRabbit on #130): matches the composite FK the
    -- production schema declares (see `CREATE_TRANSACTIONS_DETAIL_TABLE`
    -- above). Test fixtures seed EXPENSE into CATEGORY1 so happy paths
    -- pass unchanged; the FK now also lets the atomicity pin drive
    -- DETAIL_INSERT into a deterministic FK failure by supplying a
    -- CATEGORY1_CODE that isn't seeded.
    FOREIGN KEY (USER_ID, CATEGORY1_CODE)
        REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE),
    CHECK (ITEM_NAME != '')
)
"#;

#[cfg(test)]
pub const TEST_TRANSACTION_INSERT_CATEGORY2: &str =
    "INSERT INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER, CATEGORY2_NAME) VALUES (2, 'EXPENSE', 'FOOD', 1, '食費')";

#[cfg(test)]
pub const TEST_TRANSACTION_INSERT_CATEGORY3: &str =
    "INSERT INTO CATEGORY3 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, DISPLAY_ORDER, CATEGORY3_NAME) VALUES (2, 'EXPENSE', 'FOOD', 'GROCERY', 1, '食料品')";


// ============================================================================
// Test queries for holiday service
// ============================================================================

#[cfg(test)]
pub const TEST_HOLIDAY_CREATE_USERS_TABLE: &str = r#"
CREATE TABLE USERS (
    USER_ID INTEGER PRIMARY KEY,
    NAME TEXT NOT NULL,
    PAW TEXT NOT NULL,
    ROLE INTEGER NOT NULL,
    HOLIDAY_LOCALE TEXT DEFAULT 'JP',
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now'))
)
"#;

#[cfg(test)]
pub const TEST_HOLIDAY_INSERT_USER: &str =
    "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, HOLIDAY_LOCALE) VALUES (?, ?, 'hash', 1, ?)";

#[cfg(test)]
pub const TEST_HOLIDAY_INSERT_STANDARD: &str =
    "INSERT INTO HOLIDAYS_STANDARD (LOCALE, HOLIDAY_DATE, HOLIDAY_NAME) VALUES (?, ?, ?)";

#[cfg(test)]
pub const TEST_HOLIDAY_INSERT_CUSTOM: &str =
    "INSERT INTO HOLIDAYS_USER_CUSTOM (USER_ID, HOLIDAY_DATE, HOLIDAY_NAME) VALUES (?, ?, ?)";

// ============================================================================
// Test queries for db migrations
// ============================================================================

// Pre-v2.1.0 USERS schema: no HOLIDAY_LOCALE / WEEK_START_DAY / period columns.
#[cfg(test)]
pub const TEST_DB_CREATE_LEGACY_USERS_TABLE: &str = r#"
CREATE TABLE USERS (
    USER_ID INTEGER PRIMARY KEY,
    NAME TEXT NOT NULL,
    PAW TEXT NOT NULL,
    ROLE INTEGER NOT NULL,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now'))
)
"#;

// Pre-v2.1.0 TRANSACTIONS_HEADER schema: no RULE_ID, but carries the obsolete
// linked-list columns an unreleased dev build added.
#[cfg(test)]
pub const TEST_DB_CREATE_LEGACY_HEADER_TABLE: &str = r#"
CREATE TABLE TRANSACTIONS_HEADER (
    TRANSACTION_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    FROM_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TO_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TRANSACTION_DATE DATETIME NOT NULL,
    TOTAL_AMOUNT INTEGER NOT NULL,
    GROUP_HEAD INTEGER,
    NEXT_TRANSACTION_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now'))
)
"#;

// v2.x USERS with the salt column and the table of the field-by-field
// encryption, both removed in v3.0.0.
#[cfg(test)]
pub const TEST_DB_CREATE_USERS_WITH_ENCRYPTION_SALT: &str = r#"
CREATE TABLE USERS (
    USER_ID INTEGER PRIMARY KEY,
    NAME TEXT NOT NULL,
    PAW TEXT NOT NULL,
    ROLE INTEGER NOT NULL,
    ENCRYPTION_SALT BLOB,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now'))
)
"#;

#[cfg(test)]
pub const TEST_DB_CREATE_ENCRYPTED_FIELDS_TABLE: &str = r#"
CREATE TABLE ENCRYPTED_FIELDS (
    FIELD_ID INTEGER NOT NULL PRIMARY KEY,
    TABLE_NAME VARCHAR(128) NOT NULL,
    COLUMN_NAME VARCHAR(128) NOT NULL
)
"#;

#[cfg(test)]
pub const TEST_DB_INSERT_USER_WITH_ENCRYPTION_SALT: &str =
    "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENCRYPTION_SALT) VALUES (2, 'alice', 'hash', 1, x'00')";

#[cfg(test)]
pub const TEST_DB_GET_USER_NAME: &str = "SELECT NAME FROM USERS WHERE USER_ID = ?";

#[cfg(test)]
pub const TEST_DB_COUNT_TABLE_COLUMN: &str =
    "SELECT COUNT(*) FROM pragma_table_info(?) WHERE name = ?";

#[cfg(test)]
pub const TEST_DB_COUNT_TABLE: &str =
    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?";

#[cfg(test)]
pub const TEST_DB_COUNT_INDEX: &str =
    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = ?";

#[cfg(test)]
pub const TEST_DB_COUNT_STANDARD_HOLIDAYS: &str =
    "SELECT COUNT(*) FROM HOLIDAYS_STANDARD WHERE LOCALE = 'JP'";

// ============================================================================
// Additional test queries for account service
// ============================================================================

#[cfg(test)]
pub const TEST_ACCOUNT_INSERT_HEADER: &str = r#"
INSERT INTO TRANSACTIONS_HEADER
    (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE,
     TRANSACTION_DATE, TOTAL_AMOUNT, IS_SCHEDULED)
VALUES (?, ?, ?, ?, ?, ?, ?)
"#;

#[cfg(test)]
pub const TEST_ACCOUNT_GET_IS_DISABLED: &str =
    "SELECT IS_DISABLED FROM ACCOUNTS WHERE USER_ID = ? AND ACCOUNT_CODE = ?";

#[cfg(test)]
pub const TEST_ACCOUNT_INSERT_NONE_TEMPLATE: &str = r#"
INSERT INTO ACCOUNT_TEMPLATES (TEMPLATE_CODE, TEMPLATE_NAME_JA, TEMPLATE_NAME_EN, DISPLAY_ORDER)
VALUES ('NONE', '指定なし', 'Unspecified', 0)
"#;

#[cfg(test)]
#[path = "unit_tests/sql_queries.rs"]
mod tests;

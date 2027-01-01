use crate::sql_queries;
use crate::types::master_data::MasterCrudSpec;

// User role constants
pub const ROLE_ADMIN: i64 = 0;
pub const ROLE_USER: i64 = 1;
/// Reserved for test validation of role constants
#[allow(dead_code)]
pub const ROLE_VISIT: i64 = 999;

/// The per-user "unspecified" account. Transactions and recurring rules
/// point at it (through a foreign key) when a side has no account.
pub const NONE_ACCOUNT_CODE: &str = "NONE";

// Database constants
pub const DB_DIR_NAME: &str = ".kakeibon";
/// The single database of versions before per-user encryption. Still read
/// to move each user's data into their own database.
pub const DB_FILE_NAME: &str = "KakeiBonDB.sqlite3";
/// Not encrypted: what is needed before anyone logs in (user names,
/// password hashes, the wrapped database keys, screen text). No household
/// data goes here.
pub const COMMON_DB_FILE_NAME: &str = "KakeiBonCommon.sqlite3";
/// One encrypted database per user: `<DB_DIR_NAME>/users/<USER_ID>.sqlite3`.
pub const USER_DB_DIR_NAME: &str = "users";
pub const USER_DB_FILE_EXTENSION: &str = "sqlite3";
/// Files SQLite keeps beside a database in WAL mode. Removed together with
/// the database file.
pub const SQLITE_SIDE_FILE_SUFFIXES: [&str; 2] = ["-wal", "-shm"];

/// A user's database is built under `<USER_ID>.sqlite3` + this suffix while
/// their rows move from the older database, and renamed when complete, so a
/// move that stops midway never leaves a file under the real name.
pub const USER_DB_MOVING_SUFFIX: &str = ".moving";

/// Inserted between a database's file name and the time stamp of the copy
/// the bulk recalculation of totals takes first
/// (`<db file>.backup_before_recalc_<time>`, plus its change journal in
/// older versions).
pub const RECALCULATION_BACKUP_MARKER: &str = ".backup_before_recalc_";
/// `YYYYMMDD` and `HHMMSS` in that time stamp.
pub const RECALCULATION_BACKUP_DATE_LEN: usize = 8;
pub const RECALCULATION_BACKUP_TIME_LEN: usize = 6;
/// Added to a backup's name for its change journal in older versions.
pub const RECALCULATION_JOURNAL_EXTENSION: &str = ".changes.json";

// Language constants
pub const LANG_ENGLISH: &str = "en";
pub const LANG_JAPANESE: &str = "ja";
pub const LANG_DEFAULT: &str = LANG_JAPANESE;

// Font size constants
pub const FONT_SIZE_SMALL: &str = "small";
pub const FONT_SIZE_MEDIUM: &str = "medium";
pub const FONT_SIZE_LARGE: &str = "large";
pub const FONT_SIZE_DEFAULT: &str = FONT_SIZE_MEDIUM;

// Session source_screen values accepted for the side-trip pattern
// (must match res/js/consts.js SOURCE_SCREEN_*)
pub const SOURCE_SCREEN_TRANSACTION_MGMT: &str = "transaction_mgmt";
pub const VALID_SOURCE_SCREENS: &[&str] = &[SOURCE_SCREEN_TRANSACTION_MGMT];

// Tax rounding mode constants
pub const TAX_ROUND_DOWN: i64 = 0;
pub const TAX_ROUND_HALF_UP: i64 = 1;
pub const TAX_ROUND_UP: i64 = 2;

// Tax inclusion type constants (used in tests)
#[allow(dead_code)]
pub const TAX_INCLUDED: i64 = 0;  // 内税 - tax is included in prices
#[allow(dead_code)]
pub const TAX_EXCLUDED: i64 = 1;  // 外税 - tax is calculated separately

// Years of Japanese holidays seeded at every startup, relative to the current
// year (db.rs::seed_japanese_holidays). Recurring rules may only span these
// years, so their holiday shift always has holiday data (latent-audit M15)
// and a typo in the year cannot generate an unbounded number of occurrences
// (latent-audit M18). Mirrored in res/js/consts.js.
pub const HOLIDAY_SEED_YEARS_BACK: i32 = 5;
pub const HOLIDAY_SEED_YEARS_AHEAD: i32 = 10;

/// Largest recurring-rule interval (days / weeks / months / years); matches
/// the form's `max="999"`. Larger values overflowed the signed month / year
/// arithmetic of the generators (CodeRabbit on #171).
pub const MAX_PERIOD_INTERVAL: u32 = 999;

// Recurring scheduled transactions (v2.1.0) — HOLIDAY_SHIFT_TYPE column values
pub const HOLIDAY_SHIFT_NONE: i32 = 0;
pub const HOLIDAY_SHIFT_PREV: i32 = 1;
pub const HOLIDAY_SHIFT_NEXT: i32 = 2;

// Recurring scheduled transactions — PERIOD_UNIT column values
pub const PERIOD_UNIT_DAY: &str = "DAY";
pub const PERIOD_UNIT_WEEK: &str = "WEEK";
pub const PERIOD_UNIT_MONTH: &str = "MONTH";
pub const PERIOD_UNIT_YEAR: &str = "YEAR";

// Recurring scheduled transactions — MONTH_DAY_RULE_TYPE column values
pub const MONTH_DAY_RULE_TYPE_DAY: &str = "DAY";
pub const MONTH_DAY_RULE_TYPE_DAY_OR_END: &str = "DAY_OR_END";
pub const MONTH_DAY_RULE_TYPE_END: &str = "END";
pub const MONTH_DAY_RULE_TYPE_NTH_WEEKDAY: &str = "NTH_WEEKDAY";

// Bounded-field length limits (in characters, not bytes).
// Paired with `validation.max_length` i18n key for the user-facing message.
pub const MAX_NAME_LEN: usize = 128;          // USERS.NAME, CATEGORY*_NAME, ACCOUNTS.ACCOUNT_NAME, SHOPS/MANUFACTURERS/PRODUCTS names
pub const MAX_ACCOUNT_CODE_LEN: usize = 50;   // ACCOUNTS.ACCOUNT_CODE (checked on add; the code cannot be changed afterwards)
#[allow(dead_code)]
pub const MAX_I18N_NAME_LEN: usize = 256;     // CATEGORY*_I18N.*_NAME_I18N
pub const MAX_ITEM_NAME_LEN: usize = 200;     // TRANSACTIONS_DETAIL.ITEM_NAME, RECURRING_RULE_DETAILS.ITEM_NAME
#[allow(dead_code)]
pub const MAX_RULE_NAME_LEN: usize = 200;     // RECURRING_RULES.RULE_NAME
pub const MAX_MEMO_LEN: usize = 1000;         // MEMOS.MEMO_TEXT (used by transactions and recurring rules)

// Minimum password length in Unicode scalar values (chars), not bytes.
// The frontend counts UTF-16 code units via String.prototype.length, which
// matches char count for BMP input (including all Japanese kana/kanji), so
// the backend must count chars too — otherwise a 6-char Japanese password
// reaches 16 bytes and slips through the length gate while the frontend
// (correctly) rejects it. See `validation::validate_password`.
pub const MIN_PASSWORD_LENGTH: usize = 16;

// ============================================================================
// Entity and field labels
// ============================================================================

// English names put into backend error messages ("Account not found",
// "Username cannot be empty"); the screens translate them by error code.
pub const ACCOUNT_ENTITY_LABEL: &str = "Account";
pub const ACCOUNT_CODE_LABEL: &str = "Account code";
pub const ACCOUNT_NAME_LABEL: &str = "Account name";
pub const CATEGORY_ENTITY_LABEL: &str = "Category";
pub const RECURRING_RULE_ENTITY_LABEL: &str = "Recurring rule";
pub const TRANSACTION_ENTITY_LABEL: &str = "Transaction";
pub const USER_ENTITY_LABEL: &str = "User";
/// Shared by `services::user_management` and `services::auth` so both
/// user-creation paths report the same "Username cannot be empty" / length
/// messages.
pub const USERNAME_LABEL: &str = "Username";

// ============================================================================
// Master data (shops, manufacturers, products)
// ============================================================================

// Full description of each master's SQL surface + labels. Consumed by the
// generic `services::master_data` helpers so the shared prelude (duplicate
// check + not-found mapping) stays out of the service modules. Fable-5 review #26.
pub const SHOP_CRUD_SPEC: MasterCrudSpec = MasterCrudSpec {
    entity_label: "Shop",
    name_label: "Shop name",
    check_duplicate_for_add_sql: sql_queries::SHOP_CHECK_DUPLICATE_FOR_ADD,
    check_duplicate_for_update_sql: sql_queries::SHOP_CHECK_DUPLICATE_FOR_UPDATE,
    delete_sql: sql_queries::SHOP_DELETE,
};
pub const MANUFACTURER_CRUD_SPEC: MasterCrudSpec = MasterCrudSpec {
    entity_label: "Manufacturer",
    name_label: "Manufacturer name",
    check_duplicate_for_add_sql: sql_queries::MANUFACTURER_CHECK_DUPLICATE_FOR_ADD,
    check_duplicate_for_update_sql: sql_queries::MANUFACTURER_CHECK_DUPLICATE_FOR_UPDATE,
    delete_sql: sql_queries::MANUFACTURER_DELETE,
};
pub const PRODUCT_CRUD_SPEC: MasterCrudSpec = MasterCrudSpec {
    entity_label: "Product",
    name_label: "Product name",
    check_duplicate_for_add_sql: sql_queries::PRODUCT_CHECK_DUPLICATE_FOR_ADD,
    check_duplicate_for_update_sql: sql_queries::PRODUCT_CHECK_DUPLICATE_FOR_UPDATE,
    delete_sql: sql_queries::PRODUCT_DELETE,
};

// ============================================================================
// Transactions
// ============================================================================

/// Largest amount (yen) a transaction header, a detail or a recurring rule
/// accepts; matches the forms' `max="999999999"`. The error messages spell
/// it out as "999,999,999".
pub const MAX_AMOUNT: i64 = 999_999_999;

/// Upper bound for page size in paginated transaction listings.
pub const MAX_PER_PAGE: i64 = 500;

/// The (rounding, tax inclusion) pairs the recalculation tries, in order,
/// when it looks for settings that reproduce a header's stored total
/// (`services::transaction::find_matching_pattern`).
pub const TAX_SETTING_CANDIDATES: [(i64, i64); 4] = [
    (TAX_ROUND_DOWN, TAX_EXCLUDED),
    (TAX_ROUND_HALF_UP, TAX_EXCLUDED),
    (TAX_ROUND_UP, TAX_EXCLUDED),
    (TAX_ROUND_DOWN, TAX_INCLUDED),
];

// ============================================================================
// Aggregation
// ============================================================================

/// Years the aggregation screens and commands accept (inclusive); matches
/// the year inputs' `min="1900" max="2100"`. Mirrored in res/js/consts.js.
pub const MIN_YEAR: i32 = 1900;
pub const MAX_YEAR: i32 = 2100;

/// Group key of the Category2 / Category3 / Product group that holds headers
/// without details (latent-audit M10).
pub const NO_DETAILS_GROUP_KEY: &str = "__NO_DETAILS__";

// ============================================================================
// Recurring rules
// ============================================================================

/// How far outside the rule's period a calendar date is still generated so
/// that a holiday shift can bring it inside (latent-scan2 R1). Matches the
/// ±14-day window `holiday::fetch_holidays` loads.
pub const HOLIDAY_SHIFT_WINDOW_DAYS: u64 = 14;

// ============================================================================
// Encryption
// ============================================================================

/// Width (in bytes) of the Argon2 salt stored per user in USERS.ENCRYPTION_SALT.
/// 16 bytes is the sweet spot: comfortably above the 8-byte lower bound
/// `derive_encryption_key` enforces (and comfortably above the 4-byte
/// `user_id` width the pre-fix code used), while still small enough to
/// go into the row without ceremony.
pub const ENCRYPTION_SALT_LEN: usize = 16;

/// Argon2 associated data for the field-encryption key (Devin security
/// review, round 3). It keeps the key apart from the password hash in
/// `USERS.PAW`: both use the same Argon2id parameters, and without this
/// tag, someone who copies the hash's salt into `USERS.ENCRYPTION_SALT`
/// could use the stored hash bytes as the key. Changing it changes every
/// key, so bump the version only together with a re-encryption step.
pub const ENCRYPTION_KEY_CONTEXT: &[u8] = b"KakeiBon field key v1";

/// Length in bytes of a SQLCipher database key. The key is random, not a
/// password, so it is handed to SQLCipher as raw bytes and no key
/// derivation runs when a connection opens.
pub const DATABASE_KEY_LEN: usize = 32;

/// SQLCipher pragma that unlocks an encrypted database. sqlx runs it
/// before any other pragma on every new connection.
pub const SQLCIPHER_KEY_PRAGMA: &str = "key";

/// Argon2 associated data for the key that wraps a database key (or the
/// administrator's secret key) with a password or recovery code. It keeps
/// that key apart from the password hash and the old field key, which use
/// the same Argon2id parameters. Changing it makes every stored wrap
/// unreadable. At most 32 bytes (Argon2 limit).
pub const KEY_WRAP_CONTEXT: &[u8] = b"KakeiBon database key wrap v1";

/// Length in bytes of the random Argon2 salt stored with each wrapped key.
pub const KEY_WRAP_SALT_LEN: usize = 16;

/// Length in bytes of an AES-GCM nonce, stored in front of each wrapped key.
pub const AES_GCM_NONCE_LEN: usize = 12;

/// Length in bytes of an X25519 key (the administrator's public and
/// secret keys for sealed boxes).
pub const ADMIN_KEY_LEN: usize = 32;

/// What a wrapped key is for. Each is authenticated together with the user
/// id (`<purpose>:<user_id>`), so a wrap copied onto another user, or used
/// for another purpose, does not open.
pub const KEY_PURPOSE_USER_DATABASE: &str = "user-database-key";
pub const KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD: &str = "admin-secret-by-password";
pub const KEY_PURPOSE_ADMIN_SECRET_BY_RECOVERY_CODE: &str = "admin-secret-by-recovery-code";

/// Letters of an administrator recovery code: Crockford base32, which
/// leaves out I, L, O and U so a code copied by hand is not misread.
pub const RECOVERY_CODE_ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// A recovery code is 6 groups of 4 letters joined by `-`: 24 letters of
/// 5 bits each, 120 random bits.
pub const RECOVERY_CODE_GROUP_COUNT: usize = 6;
pub const RECOVERY_CODE_GROUP_LEN: usize = 4;
pub const RECOVERY_CODE_SEPARATOR: char = '-';

/// Result-column name given to `ROWID` in the re-encryption SELECT
/// (`EncryptionService` password change), so each row's ROWID is read by
/// name. Not a table column; only lives inside that one query.
pub const REENCRYPT_ROWID_ALIAS: &str = "REENCRYPT_ROWID";

// ============================================================================
// Settings file
// ============================================================================

/// Most `<name>.corrupt[.N]` backups kept of an unreadable settings file
/// (`SettingsManager::back_up_corrupt_file`).
pub const MAX_CORRUPT_SETTINGS_BACKUPS: u32 = 100;

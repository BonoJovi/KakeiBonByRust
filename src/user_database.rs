//! Each user's own encrypted database: `~/.kakeibon/users/<USER_ID>.sqlite3`.
//!
//! The file holds the same tables as the common database, with only that
//! user's rows (plus the shared screen text and holidays), so every query
//! works on it unchanged. It is opened at login with the key unwrapped by
//! the user's password, and closed at logout.

use std::path::{Path, PathBuf};
use sqlx::sqlite::SqlitePool;
use sqlx::{SqliteConnection, SqliteExecutor};
use tokio::sync::Mutex;
use zeroize::Zeroizing;
use crate::consts::{
    ADMIN_KEY_LEN, DATABASE_KEY_LEN, KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, KEY_PURPOSE_ADMIN_SECRET_BY_RECOVERY_CODE,
    KEY_PURPOSE_USER_DATABASE, SQLITE_SIDE_FILE_SUFFIXES, USER_DB_DIR_NAME, USER_DB_FILE_EXTENSION,
    USER_DB_MOVING_SUFFIX,
};
use crate::database_key::{
    decode_admin_public_key, encode_admin_public_key, generate_admin_key_pair,
    generate_database_key, generate_recovery_code, key_wrap_aad, normalize_recovery_code,
    open_as_admin, seal_for_admin, unwrap_key,
    wrap_key, DatabaseKeyError, WrappedKey,
};
use crate::db::Database;
#[cfg(not(test))]
use crate::db::get_data_dir;
use crate::services::category::CategoryService;
use crate::services::key_store::{self, AdminKeys};
use crate::services::recurring::RecurringService;
use crate::services::transaction::TransactionService;
pub use crate::types::user_database::{UserDatabase, UserDatabaseError};

impl std::fmt::Display for UserDatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UserDatabaseError::Database(e) => write!(f, "Database error: {}", e),
            UserDatabaseError::Key(e) => write!(f, "{}", e),
            UserDatabaseError::File(message) => write!(f, "User database file error: {}", message),
            UserDatabaseError::NoAdminKeys => write!(f, "The administrator's keys are not set up"),
            UserDatabaseError::NoDatabaseKey => write!(f, "The user has no database key"),
            UserDatabaseError::Migration(message) => write!(f, "{}", message),
            UserDatabaseError::NoLegacyDatabase => write!(f, "The database of the older version was not found"),
        }
    }
}

impl std::error::Error for UserDatabaseError {}

impl From<sqlx::Error> for UserDatabaseError {
    fn from(err: sqlx::Error) -> Self {
        UserDatabaseError::Database(err)
    }
}

impl From<DatabaseKeyError> for UserDatabaseError {
    fn from(err: DatabaseKeyError) -> Self {
        UserDatabaseError::Key(err)
    }
}

impl UserDatabase {
    fn new(user_id: i64, db: Database, path: PathBuf) -> Self {
        let pool = db.pool().clone();
        Self {
            user_id,
            category: Mutex::new(CategoryService::new(pool.clone())),
            transaction: Mutex::new(TransactionService::with_database_path(pool.clone(), path)),
            recurring: Mutex::new(RecurringService::new(pool)),
            db,
        }
    }

    pub fn user_id(&self) -> i64 {
        self.user_id
    }

    pub fn pool(&self) -> &SqlitePool {
        self.db.pool()
    }

    pub async fn close(&self) {
        self.db.close().await;
    }
}

/// `~/.kakeibon/users`
#[cfg(not(test))]
pub fn get_user_db_dir() -> PathBuf {
    get_data_dir().join(USER_DB_DIR_NAME)
}

/// Unit tests never touch `~/.kakeibon`: each service built in a test gets
/// an empty directory of its own under the system temp directory, so tests
/// running in parallel (each with its own in-memory database and its own
/// user 1, 2, ...) do not share files. The directory is left for the OS to
/// clean up.
#[cfg(test)]
pub fn get_user_db_dir() -> PathBuf {
    match tempfile::Builder::new().prefix("kakeibon-test-users-").tempdir() {
        Ok(dir) => dir.keep(),
        Err(_) => std::env::temp_dir().join(USER_DB_DIR_NAME),
    }
}

pub fn get_user_db_path(user_db_dir: &Path, user_id: i64) -> PathBuf {
    user_db_dir.join(format!("{}.{}", user_id, USER_DB_FILE_EXTENSION))
}

/// Whether any user database file is in `user_db_dir`: `<USER_ID>.sqlite3`,
/// or one still being built (`.moving`). With no USERS rows, such a file
/// means the common database went missing while the user files survived.
pub fn has_user_database_files(user_db_dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(user_db_dir) else {
        return false;
    };
    let suffix = format!(".{}", USER_DB_FILE_EXTENSION);
    let moving_suffix = format!("{}{}", suffix, USER_DB_MOVING_SUFFIX);
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().to_string();
        let id_part = name
            .strip_suffix(&moving_suffix)
            .or_else(|| name.strip_suffix(&suffix));
        id_part.is_some_and(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()))
    })
}

/// The first id from `next_id` (MAX + 1 of USERS) that has no database file.
/// A file can outlive its USERS row: a delete whose file removal has not
/// run yet (or failed), or a common database that went missing. Skipping
/// those ids means a new user never takes over someone's file.
pub fn get_free_user_id(user_db_dir: &Path, next_id: i64) -> i64 {
    let mut user_id = next_id;
    while get_user_db_path(user_db_dir, user_id).exists() {
        user_id += 1;
    }
    user_id
}

/// Where a user's database is built while their rows move from the older
/// database, before it gets its real name.
pub fn get_moving_user_db_path(user_db_dir: &Path, user_id: i64) -> PathBuf {
    append_to_path(&get_user_db_path(user_db_dir, user_id), USER_DB_MOVING_SUFFIX)
}

/// Give a moved user's database its real name, once the key is committed.
pub fn finish_moved_user_database(user_db_dir: &Path, user_id: i64) -> Result<(), UserDatabaseError> {
    let moving_path = get_moving_user_db_path(user_db_dir, user_id);
    let path = get_user_db_path(user_db_dir, user_id);
    if path.exists() {
        return Err(UserDatabaseError::File(format!("{} already exists", path.display())));
    }
    // Side files first: a WAL that was not checkpointed at close still holds
    // committed rows, and must sit beside the main file under its new name.
    for suffix in SQLITE_SIDE_FILE_SUFFIXES {
        let side_from = append_to_path(&moving_path, suffix);
        if side_from.exists() {
            let side_to = append_to_path(&path, suffix);
            std::fs::rename(&side_from, &side_to)
                .map_err(|e| UserDatabaseError::File(format!("{}: {}", side_to.display(), e)))?;
        }
    }
    std::fs::rename(&moving_path, &path)
        .map_err(|e| UserDatabaseError::File(format!("{}: {}", path.display(), e)))
}

/// Remove a moved user's database whose key was never committed.
pub fn discard_moved_user_database(user_db_dir: &Path, user_id: i64) -> Result<(), UserDatabaseError> {
    remove_database_files(&get_moving_user_db_path(user_db_dir, user_id))
}

fn append_to_path(path: &Path, suffix: &str) -> PathBuf {
    let mut appended = path.as_os_str().to_os_string();
    appended.push(suffix);
    PathBuf::from(appended)
}

/// Open a user's database at login: unwrap its key with the password and
/// bring the schema up to date. A wrong password gives
/// `UserDatabaseError::Key(WrongSecret)`.
pub async fn open_user_database(
    common_pool: &SqlitePool,
    user_db_dir: &Path,
    user_id: i64,
    password: &str,
) -> Result<UserDatabase, UserDatabaseError> {
    let stored = key_store::get_user_database_key(common_pool, user_id)
        .await?
        .ok_or(UserDatabaseError::NoDatabaseKey)?;
    let key = unwrap_key(
        &stored.password_wrap,
        password,
        &key_wrap_aad(KEY_PURPOSE_USER_DATABASE, user_id),
    )?;
    let path = get_user_db_path(user_db_dir, user_id);
    // The key was committed after a move from the older database but the
    // app stopped before the file got its real name: finish now.
    if !path.exists() && get_moving_user_db_path(user_db_dir, user_id).exists() {
        finish_moved_user_database(user_db_dir, user_id)?;
    }
    // Opening would otherwise create an empty file: a missing one must be
    // restored from a backup, not replaced by an empty household book.
    if !path.exists() {
        return Err(UserDatabaseError::File(format!("{} not found", path.display())));
    }
    let db = Database::open_encrypted(&path, &key).await?;
    if let Err(message) = db.migrate_all().await {
        db.close().await;
        return Err(UserDatabaseError::Migration(message));
    }
    Ok(UserDatabase::new(user_id, db, path))
}

/// Give a new user a database: a fresh key, stored in the common database
/// (inside the caller's transaction) wrapped with the password and sealed
/// with the administrator's public key, and the encrypted file itself,
/// created with the current schema.
///
/// The caller then adds the user's USERS row and starting data to the
/// returned database, closes it, and commits its transaction. If anything
/// fails after this returns, the caller removes the file with
/// [`remove_user_database_files`]; the transaction rollback drops the key.
pub async fn create_user_database(
    common_connection: &mut SqliteConnection,
    user_db_dir: &Path,
    user_id: i64,
    password: &str,
    admin_public_key: &[u8; ADMIN_KEY_LEN],
) -> Result<Database, UserDatabaseError> {
    let path = get_user_db_path(user_db_dir, user_id);
    let (db, _password_wrap) =
        add_empty_user_database(common_connection, user_db_dir, &path, user_id, password, admin_public_key).await?;
    if let Err(message) = db.migrate_all().await {
        db.close().await;
        remove_user_database_files(user_db_dir, user_id)?;
        return Err(UserDatabaseError::Migration(message));
    }
    Ok(db)
}

/// A fresh key for the user, stored in the common database (inside the
/// caller's transaction) wrapped with the password and sealed with the
/// administrator's public key, and an empty encrypted file at `path`, opened with it.
/// Also returns the password wrap, for a caller that records a reset.
pub(crate) async fn add_empty_user_database(
    common_connection: &mut SqliteConnection,
    user_db_dir: &Path,
    path: &Path,
    user_id: i64,
    password: &str,
    admin_public_key: &[u8; ADMIN_KEY_LEN],
) -> Result<(Database, WrappedKey), UserDatabaseError> {
    let (key, password_wrap) =
        add_new_database_key(common_connection, user_id, password, admin_public_key).await?;
    let db = create_empty_user_database(user_db_dir, path, &key).await?;
    Ok((db, password_wrap))
}

/// A fresh database key for the user, stored in the common database inside
/// the caller's transaction. The insert fails if the user already has one,
/// and waits for any other writer first, so of two runs for the same user
/// only one gets past this point.
pub(crate) async fn add_new_database_key(
    common_connection: &mut SqliteConnection,
    user_id: i64,
    password: &str,
    admin_public_key: &[u8; ADMIN_KEY_LEN],
) -> Result<(Zeroizing<[u8; DATABASE_KEY_LEN]>, WrappedKey), UserDatabaseError> {
    let key = generate_database_key();
    let password_wrap = wrap_key(&key, password, &key_wrap_aad(KEY_PURPOSE_USER_DATABASE, user_id))?;
    let admin_sealed_key = seal_for_admin(&key, admin_public_key)?;
    key_store::add_user_database_key(&mut *common_connection, user_id, &password_wrap, &admin_sealed_key).await?;
    Ok((key, password_wrap))
}

/// An empty encrypted database at `path`, which must not exist yet.
pub(crate) async fn create_empty_user_database(
    user_db_dir: &Path,
    path: &Path,
    key: &[u8; DATABASE_KEY_LEN],
) -> Result<Database, UserDatabaseError> {

    // Never replace a file that is already there: registration picks an id
    // without one (`get_free_user_id`), so an existing file belongs to
    // someone, for example after the common database went missing.
    if path.exists() {
        return Err(UserDatabaseError::File(format!("{} already exists", path.display())));
    }
    std::fs::create_dir_all(user_db_dir).map_err(|e| UserDatabaseError::File(e.to_string()))?;

    Ok(Database::open_encrypted(path, key).await?)
}

/// The administrator's public key, which seals every user's database key.
pub async fn get_admin_public_key<'e>(
    executor: impl SqliteExecutor<'e>,
) -> Result<[u8; ADMIN_KEY_LEN], UserDatabaseError> {
    let admin_keys = key_store::get_admin_keys(executor)
        .await?
        .ok_or(UserDatabaseError::NoAdminKeys)?;
    Ok(decode_admin_public_key(&admin_keys.public_key)?)
}

/// Create the administrator's key pair, store it with the secret key
/// wrapped by the password and by a new recovery code, and return the
/// public key and the recovery code (shown to the administrator once).
pub async fn create_admin_keys(
    common_connection: &mut SqliteConnection,
    admin_user_id: i64,
    password: &str,
) -> Result<([u8; ADMIN_KEY_LEN], Zeroizing<String>), UserDatabaseError> {
    let pair = generate_admin_key_pair();
    let recovery_code = generate_recovery_code();
    let admin_keys = AdminKeys {
        user_id: admin_user_id,
        public_key: encode_admin_public_key(&pair.public_key),
        password_wrap: wrap_key(
            &pair.secret_key,
            password,
            &key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, admin_user_id),
        )?,
        recovery_wrap: wrap_key(
            &pair.secret_key,
            &recovery_code,
            &key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_RECOVERY_CODE, admin_user_id),
        )?,
    };
    key_store::add_admin_keys(&mut *common_connection, &admin_keys).await?;
    Ok((pair.public_key, recovery_code))
}

/// The user's database key wrapped with `new_password`, for a password
/// change. `old_password` must open the stored wrap.
pub async fn rewrap_user_database_key<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
    old_password: &str,
    new_password: &str,
) -> Result<WrappedKey, UserDatabaseError> {
    let stored = key_store::get_user_database_key(executor, user_id)
        .await?
        .ok_or(UserDatabaseError::NoDatabaseKey)?;
    let aad = key_wrap_aad(KEY_PURPOSE_USER_DATABASE, user_id);
    let key = unwrap_key(&stored.password_wrap, old_password, &aad)?;
    Ok(wrap_key(&key, new_password, &aad)?)
}

/// The administrator's secret key wrapped with `new_password`, when
/// `user_id` is the administrator who owns the key pair; `None` for
/// anyone else.
pub async fn rewrap_admin_secret_key<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
    old_password: &str,
    new_password: &str,
) -> Result<Option<WrappedKey>, UserDatabaseError> {
    let admin_keys = match key_store::get_admin_keys(executor).await? {
        Some(admin_keys) if admin_keys.user_id == user_id => admin_keys,
        _ => return Ok(None),
    };
    let aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, user_id);
    let secret_key = unwrap_key(&admin_keys.password_wrap, old_password, &aad)?;
    Ok(Some(wrap_key(&secret_key, new_password, &aad)?))
}

/// The administrator's secret key, opened with the password at login, when
/// `user_id` owns the key pair; `None` for anyone else. It stays in memory
/// for the administrator's session, to open a user's sealed key when
/// setting a new password for them.
pub async fn open_admin_secret_key<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
    password: &str,
) -> Result<Option<Zeroizing<[u8; ADMIN_KEY_LEN]>>, UserDatabaseError> {
    let admin_keys = match key_store::get_admin_keys(executor).await? {
        Some(admin_keys) if admin_keys.user_id == user_id => admin_keys,
        _ => return Ok(None),
    };
    let aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, user_id);
    Ok(Some(unwrap_key(&admin_keys.password_wrap, password, &aad)?))
}

/// A user's database key wrapped with a password the administrator set,
/// opened from the copy sealed for the administrator.
pub async fn rewrap_user_database_key_as_admin<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
    admin_secret_key: &[u8; ADMIN_KEY_LEN],
    new_password: &str,
) -> Result<WrappedKey, UserDatabaseError> {
    let stored = key_store::get_user_database_key(executor, user_id)
        .await?
        .ok_or(UserDatabaseError::NoDatabaseKey)?;
    let key = open_as_admin(&stored.admin_sealed_key, admin_secret_key)?;
    Ok(wrap_key(&key, new_password, &key_wrap_aad(KEY_PURPOSE_USER_DATABASE, user_id))?)
}

/// The administrator's secret key, opened with the recovery code shown at
/// setup. A wrong code gives `UserDatabaseError::Key(WrongSecret)`.
pub fn open_admin_secret_key_with_recovery_code(
    admin_keys: &AdminKeys,
    recovery_code: &str,
) -> Result<Zeroizing<[u8; ADMIN_KEY_LEN]>, UserDatabaseError> {
    let aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_RECOVERY_CODE, admin_keys.user_id);
    Ok(unwrap_key(&admin_keys.recovery_wrap, &normalize_recovery_code(recovery_code), &aad)?)
}

/// The administrator's secret key wrapped with a new password.
pub fn wrap_admin_secret_key(
    admin_user_id: i64,
    admin_secret_key: &[u8; ADMIN_KEY_LEN],
    new_password: &str,
) -> Result<WrappedKey, UserDatabaseError> {
    let aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, admin_user_id);
    Ok(wrap_key(admin_secret_key, new_password, &aad)?)
}

/// Remove a user's database file and the files SQLite keeps beside it.
/// Files that are not there are fine.
pub fn remove_user_database_files(user_db_dir: &Path, user_id: i64) -> Result<(), UserDatabaseError> {
    remove_database_files(&get_user_db_path(user_db_dir, user_id))
}

/// Remove a database file and the files SQLite keeps beside it. Files that
/// are not there are fine.
pub fn remove_database_files(path: &Path) -> Result<(), UserDatabaseError> {
    let path = path.to_path_buf();
    let mut paths = vec![path.clone()];
    for suffix in SQLITE_SIDE_FILE_SUFFIXES {
        let mut side_path = path.clone().into_os_string();
        side_path.push(suffix);
        paths.push(PathBuf::from(side_path));
    }
    for path in paths {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(UserDatabaseError::File(format!("{}: {}", path.display(), e))),
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "unit_tests/user_database.rs"]
mod tests;

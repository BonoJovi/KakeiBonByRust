//! Moving data out of the single database file of versions before per-user
//! encryption, `~/.kakeibon/KakeiBonDB.sqlite3`.
//!
//! At the first start of this version the users (names, password hashes,
//! settings) are copied to the common database. Each user's own rows move
//! to their encrypted database at their first login, with the password they
//! log in with, so no temporary password is needed. The administrator logs
//! in first: that creates the key pair every user's database key is sealed
//! with. Once every user has moved, the old file is deleted.

use std::path::{Path, PathBuf};
use sqlx::sqlite::SqlitePool;
use sqlx::{Row, SqliteConnection};
use zeroize::Zeroizing;
use crate::consts::{ADMIN_KEY_LEN, ROLE_ADMIN, SQLITE_SIDE_FILE_SUFFIXES, USER_DB_MOVING_SUFFIX};
#[cfg(test)]
use crate::consts::DB_FILE_NAME;
use crate::database_key::{decode_admin_public_key, WrappedKey};
use crate::db::Database;
use crate::services::key_store;
use crate::sql_queries;
use crate::user_database::{
    add_empty_user_database, create_admin_keys, get_user_db_path, remove_database_files,
    UserDatabaseError,
};

/// `~/.kakeibon/KakeiBonDB.sqlite3`
#[cfg(not(test))]
pub fn get_legacy_db_path() -> PathBuf {
    crate::db::get_db_path()
}

/// Unit tests never touch `~/.kakeibon`: each service built in a test gets
/// a path in an empty directory of its own, where no older database exists
/// unless the test puts one there.
#[cfg(test)]
pub fn get_legacy_db_path() -> PathBuf {
    match tempfile::Builder::new().prefix("kakeibon-test-legacy-").tempdir() {
        Ok(dir) => dir.keep().join(DB_FILE_NAME),
        Err(_) => std::env::temp_dir().join("kakeibon-test-legacy-missing").join(DB_FILE_NAME),
    }
}

/// At startup: if the common database has no users yet and the older
/// database exists, bring the older one up to date and copy its users.
/// Returns whether users were copied.
pub async fn import_legacy_users(
    common_pool: &SqlitePool,
    legacy_path: &Path,
) -> Result<bool, UserDatabaseError> {
    sqlx::query(sql_queries::LEGACY_CREATE_MIGRATION_TABLE).execute(common_pool).await?;
    if !legacy_path.exists() {
        return Ok(false);
    }
    let common_users: i64 = sqlx::query_scalar(sql_queries::AUTH_COUNT_USERS)
        .fetch_one(common_pool)
        .await?;
    if common_users > 0 {
        return Ok(false);
    }

    // The same migrations as every other file, so both have the same
    // columns and each user's rows can later be copied as they are.
    let legacy = Database::open_existing(legacy_path).await?;
    let migrated = legacy.migrate_all().await;
    legacy.close().await;
    migrated.map_err(UserDatabaseError::Migration)?;

    let mut connection = common_pool.acquire().await?;
    sqlx::query(sql_queries::LEGACY_ATTACH)
        .bind(legacy_path.to_string_lossy().into_owned())
        .execute(&mut *connection)
        .await?;
    let copied = copy_legacy_users(&mut connection).await;
    let detached = sqlx::query(sql_queries::LEGACY_DETACH).execute(&mut *connection).await;
    let copied = copied?;
    detached?;
    Ok(copied)
}

async fn copy_legacy_users(connection: &mut SqliteConnection) -> Result<bool, UserDatabaseError> {
    let legacy_users: i64 = sqlx::query_scalar(sql_queries::LEGACY_COUNT_USERS)
        .fetch_one(&mut *connection)
        .await?;
    if legacy_users == 0 {
        return Ok(false);
    }
    let columns: Vec<String> = sqlx::query(sql_queries::LEGACY_GET_USERS_COLUMNS)
        .fetch_all(&mut *connection)
        .await?
        .iter()
        .map(|row| format!("\"{}\"", row.get::<String, _>("name")))
        .collect();
    let copy_users = sql_queries::LEGACY_COPY_USERS_TEMPLATE.replace("{columns}", &columns.join(", "));
    let mut tx = sqlx::Connection::begin(&mut *connection).await?;
    sqlx::query(&copy_users).execute(&mut *tx).await?;
    sqlx::query(sql_queries::LEGACY_START_MIGRATION).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}

/// At login: a user who has no database key yet still has their rows in
/// the older database. Move them now, with the password just verified.
/// The administrator's first login also creates the administrator's keys;
/// their recovery code is returned, to be shown once. A general user who
/// logs in before the administrator gets `UserDatabaseError::NoAdminKeys`.
pub async fn prepare_user_database(
    common_pool: &SqlitePool,
    user_db_dir: &Path,
    legacy_path: &Path,
    user_id: i64,
    role: i64,
    password: &str,
) -> Result<Option<Zeroizing<String>>, UserDatabaseError> {
    if key_store::get_user_database_key(common_pool, user_id).await?.is_some() {
        return Ok(None);
    }

    let mut tx = common_pool.begin().await?;
    let (admin_public_key, recovery_code) = match key_store::get_admin_keys(&mut *tx).await? {
        Some(admin_keys) => (decode_admin_public_key(&admin_keys.public_key)?, None),
        None if role == ROLE_ADMIN => {
            let (public_key, recovery_code) = create_admin_keys(&mut tx, user_id, password).await?;
            (public_key, Some(recovery_code))
        }
        None => return Err(UserDatabaseError::NoAdminKeys),
    };
    move_legacy_user_data(&mut tx, user_db_dir, legacy_path, user_id, password, &admin_public_key).await?;
    if let Err(e) = tx.commit().await {
        remove_database_files(&get_user_db_path(user_db_dir, user_id))?;
        return Err(e.into());
    }

    remove_legacy_database_if_all_moved(common_pool, legacy_path).await;
    Ok(recovery_code)
}

/// Give the user a database key (inside the caller's transaction) and an
/// encrypted database holding their own rows from the older database,
/// wrapped with `password`. Returns the password wrap. If anything fails,
/// nothing is left under the user's file name; the caller's rollback drops
/// the key.
///
/// A file already under the user's name is never touched: without a key
/// row it means the common database was lost or replaced after this user
/// moved (or another copy of the app just moved them), and that file holds
/// their newer data.
pub async fn move_legacy_user_data(
    common_connection: &mut SqliteConnection,
    user_db_dir: &Path,
    legacy_path: &Path,
    user_id: i64,
    password: &str,
    admin_public_key: &[u8; ADMIN_KEY_LEN],
) -> Result<WrappedKey, UserDatabaseError> {
    if !legacy_path.exists() {
        return Err(UserDatabaseError::NoLegacyDatabase);
    }
    let path = get_user_db_path(user_db_dir, user_id);
    if path.exists() {
        return Err(UserDatabaseError::File(format!(
            "{} already exists: restore the common database from a backup",
            path.display()
        )));
    }
    let moving_path = get_moving_path(&path);
    // Only ever written by a move, so a leftover is from one that stopped.
    remove_database_files(&moving_path)?;
    let (db, password_wrap) = add_empty_user_database(
        common_connection, user_db_dir, &moving_path, user_id, password, admin_public_key,
    ).await?;
    let copied = copy_own_rows(&db, legacy_path, user_id).await;
    db.close().await;
    let finished = copied.and_then(|()| finish_move(&moving_path, &path));
    if let Err(e) = finished {
        remove_database_files(&moving_path)?;
        return Err(e);
    }
    Ok(password_wrap)
}

fn get_moving_path(path: &Path) -> PathBuf {
    append_to_path(path, USER_DB_MOVING_SUFFIX)
}

/// Give the finished file its real name, unless one appeared meanwhile.
fn finish_move(moving_path: &Path, path: &Path) -> Result<(), UserDatabaseError> {
    if path.exists() {
        return Err(UserDatabaseError::File(format!("{} already exists", path.display())));
    }
    // Side files first: a WAL that was not checkpointed at close still holds
    // committed rows, and must sit beside the main file under its new name.
    for suffix in SQLITE_SIDE_FILE_SUFFIXES {
        let side_from = append_to_path(moving_path, suffix);
        if side_from.exists() {
            let side_to = append_to_path(path, suffix);
            std::fs::rename(&side_from, &side_to)
                .map_err(|e| UserDatabaseError::File(format!("{}: {}", side_to.display(), e)))?;
        }
    }
    std::fs::rename(moving_path, path)
        .map_err(|e| UserDatabaseError::File(format!("{}: {}", path.display(), e)))
}

fn append_to_path(path: &Path, suffix: &str) -> PathBuf {
    let mut appended = path.as_os_str().to_os_string();
    appended.push(suffix);
    PathBuf::from(appended)
}

/// Copy the whole older database into the new encrypted one, then drop
/// every other user's rows. The other users' data is never written
/// anywhere unencrypted, and VACUUM leaves none of it in free pages.
async fn copy_own_rows(db: &Database, legacy_path: &Path, user_id: i64) -> Result<(), UserDatabaseError> {
    let mut connection = db.pool().acquire().await?;
    // sqlcipher_export copies table by table, not in FK order.
    sqlx::query(sql_queries::PRAGMA_FOREIGN_KEYS_OFF).execute(&mut *connection).await?;
    sqlx::query(sql_queries::LEGACY_ATTACH_UNENCRYPTED)
        .bind(legacy_path.to_string_lossy().into_owned())
        .execute(&mut *connection)
        .await?;
    let exported = sqlx::query(sql_queries::LEGACY_EXPORT_INTO_MAIN).execute(&mut *connection).await;
    let detached = sqlx::query(sql_queries::LEGACY_DETACH).execute(&mut *connection).await;
    sqlx::query(sql_queries::PRAGMA_FOREIGN_KEYS_ON).execute(&mut *connection).await?;
    exported?;
    detached?;

    let mut tx = sqlx::Connection::begin(&mut *connection).await?;
    sqlx::query(sql_queries::LEGACY_DELETE_OTHER_USERS)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    for sql in sql_queries::LEGACY_DELETE_OTHER_USERS_CATEGORIES {
        sqlx::query(sql).bind(user_id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    sqlx::query(sql_queries::LEGACY_VACUUM).execute(&mut *connection).await?;
    drop(connection);

    db.migrate_all().await.map_err(UserDatabaseError::Migration)
}

/// A user deleted before moving: drop their rows from the older database
/// now, so nobody can read them there while the others have not moved.
/// Failing is logged, not reported: the user is gone either way, and the
/// file is deleted once everyone has moved.
pub async fn delete_legacy_user_rows(legacy_path: &Path, user_id: i64) {
    if !legacy_path.exists() {
        return;
    }
    if let Err(e) = try_delete_legacy_user_rows(legacy_path, user_id).await {
        log::warn!("Could not remove deleted user {} from the older database: {}", user_id, e);
    }
}

async fn try_delete_legacy_user_rows(legacy_path: &Path, user_id: i64) -> Result<(), sqlx::Error> {
    let legacy = Database::open_existing(legacy_path).await?;
    let deleted = async {
        let mut tx = legacy.pool().begin().await?;
        sqlx::query(sql_queries::USER_DELETE).bind(user_id).execute(&mut *tx).await?;
        for sql in sql_queries::USER_DELETE_CATEGORIES {
            sqlx::query(sql).bind(user_id).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        sqlx::query(sql_queries::LEGACY_VACUUM).execute(legacy.pool()).await?;
        Ok::<(), sqlx::Error>(())
    }.await;
    legacy.close().await;
    deleted
}

/// Delete the older database once no user's rows are left only there, if
/// this is the file whose users were imported and the move is not marked
/// finished. Failing to delete it is logged, not reported: everyone's data
/// is safe in their own file, and the next start tries again.
pub async fn remove_legacy_database_if_all_moved(common_pool: &SqlitePool, legacy_path: &Path) {
    if !legacy_path.exists() {
        return;
    }
    if let Err(e) = try_remove_legacy_database(common_pool, legacy_path).await {
        log::warn!("Could not remove the database of the older version: {}", e);
    }
}

async fn try_remove_legacy_database(common_pool: &SqlitePool, legacy_path: &Path) -> Result<(), UserDatabaseError> {
    let pending: i64 = sqlx::query_scalar(sql_queries::LEGACY_COUNT_PENDING_MIGRATION)
        .fetch_one(common_pool)
        .await?;
    if pending == 0 || key_store::count_users_without_database_key(common_pool).await? > 0 {
        return Ok(());
    }
    remove_database_files(legacy_path)?;
    sqlx::query(sql_queries::LEGACY_FINISH_MIGRATION).execute(common_pool).await?;
    Ok(())
}

#[cfg(test)]
#[path = "unit_tests/legacy_database.rs"]
mod tests;

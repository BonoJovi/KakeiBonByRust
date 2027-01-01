//! The key tables of the common database: each user's database key
//! (wrapped with their password and sealed for the administrator), the
//! administrator's key pair, and the record of password resets.
//!
//! Only storage lives here. Making and opening the wraps is in
//! `database_key.rs`.

use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqliteExecutor};
use crate::sql_queries;
use crate::types::database_key::WrappedKey;
pub use crate::types::key_store::{AdminKeys, PasswordResetLogEntry, UserDatabaseKey};

/// Create the key tables. Run on the common database only.
pub async fn create_key_tables(
    pool: &sqlx::SqlitePool,
) -> Result<(), sqlx::Error> {
    for sql in sql_queries::KEY_STORE_CREATE_TABLES {
        sqlx::query(sql).execute(pool).await?;
    }
    Ok(())
}

pub async fn add_user_database_key<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
    password_wrap: &WrappedKey,
    admin_sealed_key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(sql_queries::KEY_STORE_INSERT_USER_DATABASE_KEY)
        .bind(user_id)
        .bind(&password_wrap.salt)
        .bind(&password_wrap.ciphertext)
        .bind(admin_sealed_key)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_user_database_key<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
) -> Result<Option<UserDatabaseKey>, sqlx::Error> {
    let row = sqlx::query(sql_queries::KEY_STORE_GET_USER_DATABASE_KEY)
        .bind(user_id)
        .fetch_optional(executor)
        .await?;
    Ok(row.map(|row| to_user_database_key(&row)))
}

/// Store the wrap made with the password the user chose themselves.
pub async fn update_user_password_wrap<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
    password_wrap: &WrappedKey,
) -> Result<(), sqlx::Error> {
    sqlx::query(sql_queries::KEY_STORE_UPDATE_USER_PASSWORD_WRAP)
        .bind(&password_wrap.salt)
        .bind(&password_wrap.ciphertext)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Store the wrap made with a password the administrator set, and when.
pub async fn reset_user_password_wrap<'e>(
    executor: impl SqliteExecutor<'e>,
    user_id: i64,
    password_wrap: &WrappedKey,
    reset_dt: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(sql_queries::KEY_STORE_RESET_USER_PASSWORD_WRAP)
        .bind(&password_wrap.salt)
        .bind(&password_wrap.ciphertext)
        .bind(reset_dt)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

/// How many users have no database key yet (their data is still in the
/// database of an older version).
pub async fn count_users_without_database_key<'e>(
    executor: impl SqliteExecutor<'e>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(sql_queries::KEY_STORE_COUNT_USERS_WITHOUT_DATABASE_KEY)
        .fetch_one(executor)
        .await
}

pub async fn add_admin_keys<'e>(
    executor: impl SqliteExecutor<'e>,
    admin_keys: &AdminKeys,
) -> Result<(), sqlx::Error> {
    sqlx::query(sql_queries::KEY_STORE_INSERT_ADMIN_KEYS)
        .bind(admin_keys.user_id)
        .bind(&admin_keys.public_key)
        .bind(&admin_keys.password_wrap.salt)
        .bind(&admin_keys.password_wrap.ciphertext)
        .bind(&admin_keys.recovery_wrap.salt)
        .bind(&admin_keys.recovery_wrap.ciphertext)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_admin_keys<'e>(
    executor: impl SqliteExecutor<'e>,
) -> Result<Option<AdminKeys>, sqlx::Error> {
    let row = sqlx::query(sql_queries::KEY_STORE_GET_ADMIN_KEYS)
        .fetch_optional(executor)
        .await?;
    Ok(row.map(|row| AdminKeys {
        user_id: row.get("USER_ID"),
        public_key: row.get("PUBLIC_KEY"),
        password_wrap: WrappedKey {
            salt: row.get("PASSWORD_SALT"),
            ciphertext: row.get("PASSWORD_WRAPPED_SECRET"),
        },
        recovery_wrap: WrappedKey {
            salt: row.get("RECOVERY_SALT"),
            ciphertext: row.get("RECOVERY_WRAPPED_SECRET"),
        },
    }))
}

/// Store the administrator's secret key wrapped with a new password.
pub async fn update_admin_password_wrap<'e>(
    executor: impl SqliteExecutor<'e>,
    password_wrap: &WrappedKey,
) -> Result<(), sqlx::Error> {
    sqlx::query(sql_queries::KEY_STORE_UPDATE_ADMIN_PASSWORD_WRAP)
        .bind(&password_wrap.salt)
        .bind(&password_wrap.ciphertext)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn add_password_reset_log<'e>(
    executor: impl SqliteExecutor<'e>,
    entry: &PasswordResetLogEntry,
) -> Result<(), sqlx::Error> {
    sqlx::query(sql_queries::KEY_STORE_INSERT_PASSWORD_RESET_LOG)
        .bind(entry.admin_user_id)
        .bind(&entry.admin_name)
        .bind(entry.target_user_id)
        .bind(&entry.target_name)
        .bind(&entry.reset_dt)
        .execute(executor)
        .await?;
    Ok(())
}

/// Newest first.
pub async fn list_password_reset_log<'e>(
    executor: impl SqliteExecutor<'e>,
) -> Result<Vec<PasswordResetLogEntry>, sqlx::Error> {
    let rows = sqlx::query(sql_queries::KEY_STORE_LIST_PASSWORD_RESET_LOG)
        .fetch_all(executor)
        .await?;
    Ok(rows
        .iter()
        .map(|row| PasswordResetLogEntry {
            log_id: row.get("LOG_ID"),
            admin_user_id: row.get("ADMIN_USER_ID"),
            admin_name: row.get("ADMIN_NAME"),
            target_user_id: row.get("TARGET_USER_ID"),
            target_name: row.get("TARGET_NAME"),
            reset_dt: row.get("RESET_DT"),
        })
        .collect())
}

fn to_user_database_key(row: &SqliteRow) -> UserDatabaseKey {
    UserDatabaseKey {
        user_id: row.get("USER_ID"),
        password_wrap: WrappedKey {
            salt: row.get("PASSWORD_SALT"),
            ciphertext: row.get("PASSWORD_WRAPPED_KEY"),
        },
        admin_sealed_key: row.get("ADMIN_SEALED_KEY"),
        password_reset_dt: row.get("PASSWORD_RESET_DT"),
    }
}

#[cfg(test)]
#[path = "unit_tests/key_store.rs"]
mod tests;

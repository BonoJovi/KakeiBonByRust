//! Enums and data structs of `user_database.rs`.

use tokio::sync::Mutex;
use crate::db::Database;
use crate::services::category::CategoryService;
use crate::services::recurring::RecurringService;
use crate::services::transaction::TransactionService;

/// The logged-in user's open database and the services that work on it.
/// Built only by `user_database::open_user_database`.
pub struct UserDatabase {
    pub(crate) user_id: i64,
    pub(crate) db: Database,
    pub category: Mutex<CategoryService>,
    pub transaction: Mutex<TransactionService>,
    pub recurring: Mutex<RecurringService>,
}

#[derive(Debug)]
pub enum UserDatabaseError {
    Database(sqlx::Error),
    /// Wrapping, sealing or unwrapping a key failed.
    Key(crate::types::database_key::DatabaseKeyError),
    /// The user's database file could not be created or removed.
    File(String),
    /// The administrator's key pair is not set up yet, so a new user's key
    /// cannot be sealed for password resets.
    NoAdminKeys,
    /// The user has no database key (their data is still in the database
    /// of an older version).
    NoDatabaseKey,
    /// Bringing the user's database schema up to date failed.
    Migration(String),
    /// The user's rows are to be moved from the database of an older
    /// version, but that file is not there.
    NoLegacyDatabase,
}

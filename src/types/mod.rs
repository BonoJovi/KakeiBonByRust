//! Enums and data structs, one file per responsibility. Each file holds the
//! types of the module with the same name; that module re-exports them, so
//! paths such as `services::transaction::TransactionHeader` keep working.

pub mod transaction;
pub mod aggregation;
pub mod recurring;
pub mod holiday;
pub mod account;
pub mod shop;
pub mod manufacturer;
pub mod product;
pub mod master_data;
pub mod category;
pub mod auth;
pub mod session;
pub mod user_management;
pub mod encryption;
pub mod i18n;
pub mod settings;
pub mod security;
pub mod crypto;
pub mod database_key;
pub mod key_store;
pub mod user_database;

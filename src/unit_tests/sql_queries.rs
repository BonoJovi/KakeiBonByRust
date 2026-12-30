use super::*;

// Created/updated timestamps (ENTRY_DT / UPDATE_DT) are stored in UTC
// everywhere: `datetime('now')` in SQL and `chrono::Utc::now()` in Rust.
// A few places wrote local time instead, so the stored values did not
// agree with each other. The needle is built at run time so this test's
// own source does not match it.
fn local_time_modifier() -> String {
    format!("'{}{}'", "local", "time")
}

#[test]
fn test_sql_queries_store_timestamps_in_utc() {
    let source = include_str!("../sql_queries.rs");
    assert!(
        !source.contains(&local_time_modifier()),
        "sql_queries.rs must store ENTRY_DT / UPDATE_DT with datetime('now') (UTC), not local time"
    );
}

#[test]
fn test_init_sql_stores_timestamps_in_utc() {
    let init_sql = include_str!("../../res/sql/dbaccess.sql");
    assert!(
        !init_sql.contains(&local_time_modifier()),
        "dbaccess.sql must default ENTRY_DT / UPDATE_DT to datetime('now') (UTC), not local time"
    );
}

#[test]
fn test_recurring_rules_insert_sets_entry_dt_explicitly() {
    // An existing database keeps the old local-time column default
    // (SQLite cannot change a default without rebuilding the table), so
    // the insert must set ENTRY_DT itself.
    assert!(
        RECURRING_RULES_INSERT.contains("ENTRY_DT"),
        "RECURRING_RULES_INSERT must set ENTRY_DT instead of relying on the column default"
    );
    assert!(RECURRING_RULES_INSERT.contains("datetime('now')"));
}

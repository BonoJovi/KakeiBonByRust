use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::Acquire; // for `PoolConnection::begin`
use sqlx::Executor;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;
use crate::consts::{COMMON_DB_FILE_NAME, DATABASE_KEY_LEN, DB_DIR_NAME, DB_FILE_NAME, NONE_ACCOUNT_CODE, SQLCIPHER_KEY_PRAGMA};
use crate::sql_queries;

/// Turn an i18n seed statement of dbaccess.sql (`INSERT OR IGNORE INTO
/// I18N_RESOURCES ...`) into an upsert that brings an existing row's wording
/// up to date (latent-audit L33). Every other statement is returned as it is.
fn i18n_seed_statement(statement: &str) -> std::borrow::Cow<'_, str> {
    match statement.strip_prefix(sql_queries::I18N_SEED_INSERT_PREFIX) {
        Some(rest) => std::borrow::Cow::Owned(format!(
            "{}{}{}",
            sql_queries::I18N_SEED_UPSERT_PREFIX,
            rest,
            sql_queries::I18N_SEED_UPSERT_SUFFIX
        )),
        None => std::borrow::Cow::Borrowed(statement),
    }
}

/// Connect to a SQLite database with the given URL.
///
/// `PRAGMA foreign_keys` in SQLite is per-connection, so a pool-wide
/// `execute()` at startup only sets it on whichever connection ran
/// first — every subsequent borrower would get the SQLite default
/// (OFF) and silently skip cascade deletes. `after_connect` runs the
/// PRAGMA on every newly-established pool connection so the FK
/// contract holds for all borrowers, even after a connection is
/// replaced (idle-timeout, closed by the driver, etc.). CodeRabbit
/// on #128 called this out via the SHOPS user-cascade migration —
/// the whole point of that migration lands only when every connection
/// enforces FKs.
pub async fn connect_db(db_url: &str) -> Result<SqlitePool, sqlx::Error> {
    SqlitePoolOptions::new()
        .after_connect(|connection, _meta| {
            Box::pin(async move {
                connection.execute(sql_queries::PRAGMA_FOREIGN_KEYS_ON).await?;
                Ok(())
            })
        })
        .connect(db_url)
        .await
}

/// Open (or create) a database file encrypted with SQLCipher.
///
/// `key` is a random database key, not a password: it is passed to
/// SQLCipher as a raw key (`x'...'`), so no key derivation runs when a
/// connection opens. sqlx runs the `key` pragma first on every new
/// connection, before `foreign_keys` and anything else. A wrong key is
/// only noticed at the first statement, which fails with "file is not a
/// database"; this function runs one so the caller gets that error here.
pub async fn connect_encrypted_db(
    path: &Path,
    key: &[u8; DATABASE_KEY_LEN],
) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .pragma(SQLCIPHER_KEY_PRAGMA, raw_key_pragma_value(key).to_string())
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new().connect_with(options).await?;
    sqlx::query(sql_queries::DB_TEST_CONNECTION).execute(&pool).await?;
    sqlx::query(sql_queries::DB_PRAGMA_WAL).execute(&pool).await?;
    Ok(pool)
}

/// The `key` pragma value for a raw key: `"x'<64 hex digits>'"`.
fn raw_key_pragma_value(key: &[u8; DATABASE_KEY_LEN]) -> Zeroizing<String> {
    let mut value = Zeroizing::new(String::with_capacity(DATABASE_KEY_LEN * 2 + 5));
    value.push_str("\"x'");
    for byte in key {
        value.push_str(&format!("{:02x}", byte));
    }
    value.push_str("'\"");
    value
}

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Open (or create) the common database, which is not encrypted.
    pub async fn new() -> Result<Self, sqlx::Error> {
        let db_path = get_common_db_path();
        
        // Create directory if it doesn't exist
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| sqlx::Error::Configuration(Box::new(e)))?;
        }
        
        // Ensure the database file can be created
        let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
        let pool = connect_db(&db_url).await?;
        
        // Enable WAL mode. WAL is a database-wide setting persisted
        // in the file header, so a single `execute()` on any pool
        // connection suffices — no `after_connect` needed for it.
        sqlx::query(sql_queries::DB_PRAGMA_WAL)
            .execute(&pool)
            .await?;

        // `PRAGMA foreign_keys = ON` for every borrower is set once in
        // `connect_db`'s `after_connect` hook — see that function for
        // the rationale. Without the per-connection hook, a pool-wide
        // `execute()` here would only cover the connection that ran
        // it and later borrowers would silently skip cascade deletes.

        Ok(Database { pool })
    }
    
    /// Open an existing unencrypted database file without creating one:
    /// the single database of versions before per-user encryption.
    pub async fn open_existing(path: &Path) -> Result<Self, sqlx::Error> {
        let db_url = format!("sqlite://{}?mode=rw", path.display());
        let pool = connect_db(&db_url).await?;
        Ok(Database { pool })
    }

    /// Open (or create) one user's encrypted database.
    pub async fn open_encrypted(
        path: &Path,
        key: &[u8; DATABASE_KEY_LEN],
    ) -> Result<Self, sqlx::Error> {
        let pool = connect_encrypted_db(path, key).await?;
        Ok(Database { pool })
    }

    /// Close every connection. An encrypted database's key leaves memory
    /// with its last connection.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    /// Bring the schema up to date: `dbaccess.sql` and every migration,
    /// in order. Each step is a no-op once done, so this runs on every
    /// open, for the common database and for each user's database alike.
    pub async fn migrate_all(&self) -> Result<(), String> {
        self.initialize().await
            .map_err(|e| format!("Failed to initialize database: {}", e))?;

        // Run transaction-related table migrations
        self.migrate_transactions().await
            .map_err(|e| format!("Failed to migrate transaction tables: {}", e))?;

        // Run v2.1.0 recurring scheduled transactions migrations
        self.migrate_recurring().await
            .map_err(|e| format!("Failed to migrate recurring tables: {}", e))?;

        // Run v2.3.0 aggregation period customization migrations
        self.migrate_period_customization().await
            .map_err(|e| format!("Failed to migrate period customization columns: {}", e))?;

        // Run v2.4.0 monthly period start day holiday shift migrations
        self.migrate_period_holiday_shift().await
            .map_err(|e| format!("Failed to migrate period holiday shift column: {}", e))?;

        // Fable-5 review #15 — add ENCRYPTION_SALT to USERS and
        // backfill legacy rows with per-user random salts.
        self.migrate_encryption_salt().await
            .map_err(|e| format!("Failed to migrate encryption salt column: {}", e))?;

        // PR15 (Fable-5 #20) — dedupe SHOPS and add UNIQUE(USER_ID,
        // SHOP_NAME). No-op after the first successful run and on
        // fresh installs (they get the inline UNIQUE via dbaccess.sql).
        self.migrate_shops_unique().await
            .map_err(|e| format!("Failed to migrate SHOPS unique constraint: {}", e))?;

        // Fable-5 review #11 — SHOPS FK to USERS was missing
        // ON DELETE CASCADE, so deleting a user with SHOPS rows
        // failed and rolled back. Recreate the table with the
        // sibling-matching cascade. No-op after the first run.
        self.migrate_shops_user_id_cascade().await
            .map_err(|e| format!("Failed to migrate SHOPS FK cascade: {}", e))?;

        // Latent-audit M3 — sweep category rows left behind by
        // user deletes before the fix. No-op once none remain.
        self.cleanup_orphan_user_categories().await
            .map_err(|e| format!("Failed to clean up orphan user categories: {}", e))?;

        Ok(())
    }

    pub fn db_exists() -> bool {
        let db_path = get_db_path();
        db_path.exists()
    }
    
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
    
    /// Run every statement in `res/sql/dbaccess.sql` in a single
    /// transaction. Fable-5 review #30: the previous shape autocommitted
    /// each of the ~500 CREATE / INSERT / CREATE INDEX statements
    /// separately, which meant one fsync per statement on cold startup.
    /// Batching into one transaction turns ~500 fsyncs into 1 — a
    /// noticeable startup improvement on the desktop app, most visible
    /// on the first launch after a version upgrade when the whole i18n
    /// resource pack is being seeded. Every statement in dbaccess.sql
    /// is transaction-safe (CREATE TABLE, CREATE INDEX, and INSERT are
    /// all fine inside a tx — no PRAGMA / VACUUM / ATTACH lives there),
    /// and `INSERT OR IGNORE` keeps re-runs idempotent so a mid-tx
    /// failure on a subsequent boot still recovers cleanly.
    ///
    /// The i18n seed statements run as an upsert (see `i18n_seed_statement`)
    /// so a wording fixed in dbaccess.sql also reaches an existing database.
    pub async fn initialize(&self) -> Result<(), sqlx::Error> {
        // Remove comment lines first
        let cleaned_sql: Vec<&str> = sql_queries::INIT_SQL
            .lines()
            .filter(|line| !line.trim().starts_with("--") && !line.trim().is_empty())
            .collect();
        let sql_without_comments = cleaned_sql.join("\n");

        let mut tx = self.pool.begin().await?;
        for statement in sql_without_comments.split(';') {
            let trimmed = statement.trim();
            if !trimmed.is_empty() {
                let sql = i18n_seed_statement(trimmed);
                sqlx::query(&sql).execute(&mut *tx).await?;
            }
        }
        tx.commit().await?;

        Ok(())
    }
    
    /// Run migrations for transaction-related tables
    pub async fn migrate_transactions(&self) -> Result<(), sqlx::Error> {
        // Create MEMOS table
        sqlx::query(sql_queries::CREATE_MEMOS_TABLE)
            .execute(&self.pool)
            .await?;

        // Create TRANSACTIONS_HEADER table
        sqlx::query(sql_queries::CREATE_TRANSACTIONS_HEADER_TABLE)
            .execute(&self.pool)
            .await?;

        // Check if TRANSACTIONS_DETAIL table needs migration
        let needs_migration = self.check_transactions_detail_needs_migration().await?;

        if needs_migration {
            // Perform migration for existing table
            self.migrate_transactions_detail_table().await?;
        } else {
            // Create TRANSACTIONS_DETAIL table with new schema
            sqlx::query(sql_queries::CREATE_TRANSACTIONS_DETAIL_TABLE)
                .execute(&self.pool)
                .await?;
        }

        // Add AMOUNT_INCLUDING_TAX column if it doesn't exist (for tables created before this column was added)
        self.ensure_amount_including_tax_column().await?;

        // Fill AMOUNT_INCLUDING_TAX on legacy / sentinel rows (latent-audit H5)
        self.backfill_amount_including_tax().await?;

        // Make CATEGORY2_CODE and CATEGORY3_CODE nullable if they have NOT NULL constraint
        self.ensure_category_nullable().await?;

        // The two rebuilds above drop the detail indexes; put them back
        self.ensure_transactions_detail_indexes().await?;

        // Add IS_SCHEDULED column if it doesn't exist (for tables created before this column was added)
        self.ensure_is_scheduled_column().await?;

        // Put headers whose category1 disagrees with their details back in
        // line with the details (latent-audit M2)
        self.repair_header_category1_mismatch().await?;

        // Add PRODUCT_ID column for v2.6.0 master integration
        self.ensure_product_id_column().await?;

        Ok(())
    }

    /// Add PRODUCT_ID to TRANSACTIONS_DETAIL if absent (v2.6.0 master integration).
    /// SQLite's ALTER TABLE ADD COLUMN cannot attach a FOREIGN KEY clause, so
    /// existing DBs end up without the FK declaration; new DBs created via
    /// MIGRATE_TRANSACTIONS_DETAIL_CREATE_NEW do carry it. Integrity is
    /// preserved at the application layer (search_products_by_name only returns
    /// the user's own products, and delete-product would need to clear refs).
    async fn ensure_product_id_column(&self) -> Result<(), sqlx::Error> {
        let has_column: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info('TRANSACTIONS_DETAIL') WHERE name = 'PRODUCT_ID'"
        )
        .fetch_one(&self.pool)
        .await?;

        if has_column == 0 {
            sqlx::query("ALTER TABLE TRANSACTIONS_DETAIL ADD COLUMN PRODUCT_ID INTEGER")
                .execute(&self.pool)
                .await?;
        }

        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_transactions_detail_product ON TRANSACTIONS_DETAIL(PRODUCT_ID)"
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Re-create the TRANSACTIONS_DETAIL indexes from dbaccess.sql. A table
    /// rebuild (`migrate_transactions_detail_table`, `ensure_category_nullable`)
    /// drops them, and a fresh install always goes through the first rebuild,
    /// so without this the indexes only came back at the next start.
    async fn ensure_transactions_detail_indexes(&self) -> Result<(), sqlx::Error> {
        sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_CREATE_TRANSACTION_INDEX)
            .execute(&self.pool)
            .await?;
        sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_CREATE_CATEGORIES_INDEX)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Check if TRANSACTIONS_DETAIL table needs migration (old schema without USER_ID)
    async fn check_transactions_detail_needs_migration(&self) -> Result<bool, sqlx::Error> {
        // Check if TRANSACTIONS_DETAIL table exists
        let table_exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='TRANSACTIONS_DETAIL'"
        )
        .fetch_one(&self.pool)
        .await?;

        if table_exists == 0 {
            // Table doesn't exist, no migration needed
            return Ok(false);
        }

        // Check if USER_ID column exists
        let has_user_id: i64 = sqlx::query_scalar(sql_queries::CHECK_TRANSACTIONS_DETAIL_HAS_USER_ID)
            .fetch_one(&self.pool)
            .await?;

        // Needs migration if table exists but USER_ID column doesn't exist
        Ok(has_user_id == 0)
    }

    /// Migrate TRANSACTIONS_DETAIL table from old schema to new schema.
    ///
    /// `PRAGMA foreign_keys` is a connection-local setting in SQLite, and
    /// its value cannot be changed inside a transaction — the engine
    /// silently ignores the write mid-transaction. The previous shape
    /// (begin → `PRAGMA foreign_keys = OFF` on the tx → COPY → commit)
    /// therefore ran COPY_DATA with FK still ON, so a DB carrying any
    /// orphaned rows from earlier builds would fail with
    /// `FOREIGN KEY constraint failed` and the app would refuse to
    /// start. Additionally, running the final `PRAGMA ... = ON` against
    /// `self.pool` grabbed *some* pooled connection — not necessarily
    /// the one that had FK turned off — so the state fix was also
    /// unreliable.
    ///
    /// Fix (Fable-5 review #11): pin one connection with `pool.acquire`,
    /// flip the PRAGMA on that connection *outside* any transaction,
    /// run the migration in a transaction on the same connection,
    /// commit, then restore the PRAGMA on the same connection before it
    /// returns to the pool. On error, best-effort restore FK to avoid
    /// leaking a FK-off connection back into circulation.
    async fn migrate_transactions_detail_table(&self) -> Result<(), sqlx::Error> {
        let mut connection = self.pool.acquire().await?;

        // PRAGMA outside any transaction, on the same connection that
        // will run the migration. Any transaction bounded by BEGIN/COMMIT
        // opened after this point inherits FK = OFF.
        sqlx::query("PRAGMA foreign_keys = OFF")
            .execute(&mut *connection)
            .await?;

        let migration = async {
            let mut tx = connection.begin().await?;
            sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_CREATE_NEW)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_COPY_DATA)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_DROP_OLD)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_RENAME_NEW)
                .execute(&mut *tx)
                .await?;
            tx.commit().await
        }
        .await;

        // Restore FK on the SAME connection, regardless of migration
        // outcome — otherwise a mid-migration failure would return a
        // FK-off connection to the pool and every later borrower would
        // silently skip cascade deletes.
        let restore = sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&mut *connection)
            .await;

        migration?;
        restore?;
        Ok(())
    }

    /// Make CATEGORY2_CODE and CATEGORY3_CODE nullable by recreating the table
    async fn ensure_category_nullable(&self) -> Result<(), sqlx::Error> {
        // Check if TRANSACTIONS_DETAIL table exists
        let table_exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='TRANSACTIONS_DETAIL'"
        )
        .fetch_one(&self.pool)
        .await?;

        if table_exists == 0 {
            return Ok(());
        }

        // Check if CATEGORY2_CODE has NOT NULL constraint
        let is_not_null: i64 = sqlx::query_scalar(sql_queries::CHECK_CATEGORY2_NOT_NULL)
            .fetch_one(&self.pool)
            .await?;

        if is_not_null == 0 {
            // Already nullable
            return Ok(());
        }

        // Recreate table with nullable CATEGORY2_CODE and CATEGORY3_CODE.
        // Same PRAGMA-outside-tx / same-connection dance as
        // `migrate_transactions_detail_table` above — see that function
        // for the full rationale.
        let mut connection = self.pool.acquire().await?;

        sqlx::query("PRAGMA foreign_keys = OFF")
            .execute(&mut *connection)
            .await?;

        let migration = async {
            let mut tx = connection.begin().await?;
            sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_CREATE_NEW)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::MIGRATE_NULLABLE_CATEGORY_COPY_DATA)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_DROP_OLD)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::MIGRATE_TRANSACTIONS_DETAIL_RENAME_NEW)
                .execute(&mut *tx)
                .await?;
            tx.commit().await
        }
        .await;

        let restore = sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&mut *connection)
            .await;

        migration?;
        restore?;
        Ok(())
    }

    /// Ensure IS_SCHEDULED column exists in TRANSACTIONS_HEADER table
    async fn ensure_is_scheduled_column(&self) -> Result<(), sqlx::Error> {
        let has_column: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info('TRANSACTIONS_HEADER') WHERE name = 'IS_SCHEDULED'"
        )
        .fetch_one(&self.pool)
        .await?;

        if has_column == 0 {
            sqlx::query("ALTER TABLE TRANSACTIONS_HEADER ADD COLUMN IS_SCHEDULED INTEGER DEFAULT 0")
                .execute(&self.pool)
                .await?;
        }

        Ok(())
    }

    /// Run migrations for v2.1.0 recurring scheduled transactions feature.
    /// - Adds RULE_ID to TRANSACTIONS_HEADER (group membership for occurrences
    ///   generated from a recurring rule; NULL means a one-off entry)
    /// - Drops the obsolete linked-list columns GROUP_HEAD/NEXT_TRANSACTION_ID
    ///   from TRANSACTIONS_HEADER and FIRST_TRANSACTION_ID from RECURRING_RULES
    ///   if a previous unreleased build of this branch added them
    /// - Adds HOLIDAY_LOCALE/WEEK_START_DAY to USERS
    /// - Creates RECURRING_RULES, RECURRING_RULE_DETAILS, HOLIDAYS_STANDARD,
    ///   HOLIDAYS_USER_CUSTOM tables
    /// - Seeds HOLIDAYS_STANDARD with Japanese statutory holidays generated by
    ///   the jpholiday crate for a sliding window around the current year
    pub async fn migrate_recurring(&self) -> Result<(), sqlx::Error> {
        self.ensure_header_rule_id_column().await?;
        self.ensure_users_recurring_columns().await?;
        self.create_recurring_tables().await?;
        self.drop_obsolete_linked_list_columns().await?;
        self.seed_japanese_holidays().await?;
        Ok(())
    }

    /// Populate HOLIDAYS_STANDARD with Japanese holidays for
    /// [today-5y, today+10y+1]. The extra year keeps the January after the
    /// last year a recurring rule may cover seeded, so a "next business day"
    /// shift from Dec 31 sees 元日 (scan2-R7; `period_limits` stops one year
    /// before the last seeded one).
    ///
    /// The seeded years are written again on every startup, in one
    /// transaction: rows an older build stored with a wrong date are
    /// replaced, such as the 2021 Olympic holiday moves that jpholiday 0.1.4
    /// did not know (scan2-R3). Years before the window that an earlier
    /// startup seeded are corrected too. User holidays live in
    /// HOLIDAYS_USER_CUSTOM and are not touched.
    async fn seed_japanese_holidays(&self) -> Result<(), sqlx::Error> {
        use chrono::{Datelike, Local};
        use jpholiday::JPHoliday;

        let jp = JPHoliday::new();
        let current_year = Local::now().year();
        let window_start = current_year - crate::consts::HOLIDAY_SEED_YEARS_BACK;
        let end_year = current_year + crate::consts::HOLIDAY_SEED_YEARS_AHEAD + 1;

        let (seeded_first, _): (Option<String>, Option<String>) =
            sqlx::query_as(crate::sql_queries::HOLIDAYS_STANDARD_JP_DATE_RANGE)
                .fetch_one(&self.pool)
                .await?;
        let start_year = seeded_first
            .as_deref()
            .and_then(|d| d.get(..4))
            .and_then(|y| y.parse::<i32>().ok())
            .map_or(window_start, |y| y.min(window_start));

        let mut tx = self.pool.begin().await?;
        sqlx::query(crate::sql_queries::HOLIDAYS_STANDARD_JP_DELETE_RANGE)
            .bind(format!("{:04}-01-01", start_year))
            .bind(format!("{:04}-12-31", end_year))
            .execute(&mut *tx)
            .await?;
        for year in start_year..=end_year {
            for holiday in jp.year_holidays(year) {
                sqlx::query(crate::sql_queries::HOLIDAYS_STANDARD_JP_INSERT)
                    .bind(holiday.date.to_string())
                    .bind(holiday.name)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }

    /// Add RULE_ID to TRANSACTIONS_HEADER if absent. NULL = one-off entry.
    /// The matching index is created here too, because dbaccess.sql runs
    /// before the migration and would fail to reference RULE_ID.
    async fn ensure_header_rule_id_column(&self) -> Result<(), sqlx::Error> {
        let has_column: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info('TRANSACTIONS_HEADER') WHERE name = 'RULE_ID'"
        )
        .fetch_one(&self.pool)
        .await?;

        if has_column == 0 {
            sqlx::query("ALTER TABLE TRANSACTIONS_HEADER ADD COLUMN RULE_ID INTEGER")
                .execute(&self.pool)
                .await?;
        }

        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_transactions_header_rule ON TRANSACTIONS_HEADER(RULE_ID)"
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Drop GROUP_HEAD/NEXT_TRANSACTION_ID and RECURRING_RULES.FIRST_TRANSACTION_ID
    /// if a prior in-development build of dev-v2-recurring already added them.
    /// Released schemas never had these, so this no-ops for production users
    /// upgrading from v2.0.x. SQLite's DROP COLUMN was added in 3.35 (2021-03);
    /// our toolchain comfortably exceeds that.
    async fn drop_obsolete_linked_list_columns(&self) -> Result<(), sqlx::Error> {
        for (table, column) in [
            ("TRANSACTIONS_HEADER", "GROUP_HEAD"),
            ("TRANSACTIONS_HEADER", "NEXT_TRANSACTION_ID"),
            ("RECURRING_RULES",     "FIRST_TRANSACTION_ID"),
        ] {
            let has_column: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM pragma_table_info(?) WHERE name = ?"
            )
            .bind(table)
            .bind(column)
            .fetch_one(&self.pool)
            .await?;

            if has_column == 1 {
                let ddl = format!("ALTER TABLE {} DROP COLUMN {}", table, column);
                sqlx::query(&ddl).execute(&self.pool).await?;
            }
        }
        Ok(())
    }

    /// Add HOLIDAY_LOCALE, WEEK_START_DAY to USERS if absent.
    async fn ensure_users_recurring_columns(&self) -> Result<(), sqlx::Error> {
        for (name, ddl) in [
            ("HOLIDAY_LOCALE", "ALTER TABLE USERS ADD COLUMN HOLIDAY_LOCALE TEXT DEFAULT 'JP'"),
            ("WEEK_START_DAY", "ALTER TABLE USERS ADD COLUMN WEEK_START_DAY INTEGER DEFAULT 1"),
        ] {
            let has_column: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM pragma_table_info('USERS') WHERE name = ?"
            )
            .bind(name)
            .fetch_one(&self.pool)
            .await?;

            if has_column == 0 {
                sqlx::query(ddl).execute(&self.pool).await?;
            }
        }
        Ok(())
    }

    /// Run migrations for v2.3.0 aggregation period customization.
    /// Adds MONTH_PERIOD_START_DAY / YEAR_PERIOD_START_MONTH / YEAR_PERIOD_START_DAY
    /// to USERS. Defaults preserve the previous calendar-month / calendar-year behavior
    /// for existing users, so no backfill is required.
    pub async fn migrate_period_customization(&self) -> Result<(), sqlx::Error> {
        self.ensure_users_period_columns().await?;
        Ok(())
    }

    /// Add MONTH_PERIOD_START_DAY, YEAR_PERIOD_START_MONTH, YEAR_PERIOD_START_DAY to USERS.
    async fn ensure_users_period_columns(&self) -> Result<(), sqlx::Error> {
        for (name, ddl) in [
            ("MONTH_PERIOD_START_DAY",  "ALTER TABLE USERS ADD COLUMN MONTH_PERIOD_START_DAY INTEGER DEFAULT 1"),
            ("YEAR_PERIOD_START_MONTH", "ALTER TABLE USERS ADD COLUMN YEAR_PERIOD_START_MONTH INTEGER DEFAULT 1"),
            ("YEAR_PERIOD_START_DAY",   "ALTER TABLE USERS ADD COLUMN YEAR_PERIOD_START_DAY INTEGER DEFAULT 1"),
        ] {
            let has_column: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM pragma_table_info('USERS') WHERE name = ?"
            )
            .bind(name)
            .fetch_one(&self.pool)
            .await?;

            if has_column == 0 {
                sqlx::query(ddl).execute(&self.pool).await?;
            }
        }
        Ok(())
    }

    /// Run migrations for v2.4.0 monthly period start day holiday shift.
    /// Adds MONTH_PERIOD_HOLIDAY_SHIFT to USERS (0=None / 1=Prev / 2=Next).
    /// Default 0 preserves v2.3.0 calendar-date-fixed behavior for existing users.
    /// Yearly period start is intentionally not shifted (fiscal-year semantics).
    pub async fn migrate_period_holiday_shift(&self) -> Result<(), sqlx::Error> {
        self.ensure_users_period_holiday_shift_column().await?;
        Ok(())
    }

    /// Add MONTH_PERIOD_HOLIDAY_SHIFT to USERS if absent.
    async fn ensure_users_period_holiday_shift_column(&self) -> Result<(), sqlx::Error> {
        let has_column: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info('USERS') WHERE name = 'MONTH_PERIOD_HOLIDAY_SHIFT'"
        )
        .fetch_one(&self.pool)
        .await?;

        if has_column == 0 {
            sqlx::query("ALTER TABLE USERS ADD COLUMN MONTH_PERIOD_HOLIDAY_SHIFT INTEGER DEFAULT 0")
                .execute(&self.pool)
                .await?;
        }
        Ok(())
    }

    /// Fable-5 review #15 — per-user random salt for Argon2 key derivation.
    ///
    /// Adds `ENCRYPTION_SALT BLOB` to USERS if the column is absent, then
    /// backfills every legacy row that has `ENCRYPTION_SALT IS NULL` with
    /// a fresh cryptographically-random 16-byte salt. Safe on live DBs
    /// because `ENCRYPTED_FIELDS` is unseeded in production and no
    /// frontend path invokes `encrypt_field` / `decrypt_field` /
    /// `re_encrypt_user_data`, so there is no existing ciphertext whose
    /// old (predictable) salt we would have to preserve.
    pub async fn migrate_encryption_salt(&self) -> Result<(), sqlx::Error> {
        // Add the column (idempotent).
        let has_column: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info('USERS') WHERE name = 'ENCRYPTION_SALT'"
        )
        .fetch_one(&self.pool)
        .await?;

        if has_column == 0 {
            sqlx::query("ALTER TABLE USERS ADD COLUMN ENCRYPTION_SALT BLOB")
                .execute(&self.pool)
                .await?;
        }

        // Backfill any row whose salt is still NULL (new column, or a row
        // that skipped the register path somehow). One UPDATE per row so
        // every user ends up with a *different* salt — the whole point of
        // the fix is that attackers can't share a rainbow table across
        // users.
        let user_ids: Vec<i64> = sqlx::query_scalar(
            "SELECT USER_ID FROM USERS WHERE ENCRYPTION_SALT IS NULL"
        )
        .fetch_all(&self.pool)
        .await?;

        for user_id in user_ids {
            let salt = crate::security::generate_encryption_salt();
            sqlx::query("UPDATE USERS SET ENCRYPTION_SALT = ? WHERE USER_ID = ?")
                .bind(salt.as_slice())
                .bind(user_id)
                .execute(&self.pool)
                .await?;
        }

        Ok(())
    }

    /// PR15 (Fable-5 #20): make SHOPS.SHOP_NAME unique per user.
    ///
    /// Fresh DBs pick up `UNIQUE(USER_ID, SHOP_NAME)` from the CREATE
    /// TABLE clause in dbaccess.sql, which auto-creates the underlying
    /// index. Existing DBs may already carry duplicate rows because the
    /// old code path only ran a race-vulnerable SELECT-then-INSERT
    /// dedup check — this migration walks each duplicate group, moves
    /// live references (TRANSACTIONS_HEADER.SHOP_ID,
    /// RECURRING_RULES.SHOP_ID) onto the surviving smallest SHOP_ID,
    /// deletes the losers, then creates a manually-named UNIQUE index
    /// so the constraint is enforced going forward.
    ///
    /// Everything after the initial no-op probe runs inside a single
    /// transaction so a mid-migration failure rolls back. The migration
    /// is idempotent: re-running after success is a no-op because the
    /// probe finds the index and returns early.
    pub async fn migrate_shops_unique(&self) -> Result<(), sqlx::Error> {
        let has_unique: i64 = sqlx::query_scalar(sql_queries::SHOPS_HAS_UNIQUE_USER_NAME_INDEX)
            .fetch_one(&self.pool)
            .await?;
        if has_unique > 0 {
            // Fresh installs (auto-index from the inline UNIQUE) and DBs
            // that already went through this migration both take this
            // branch.
            return Ok(());
        }

        let mut tx = self.pool.begin().await?;

        // 1. Move any transaction / recurring-rule reference off the
        //    doomed duplicate rows and onto the surviving smallest id.
        sqlx::query(sql_queries::MIGRATE_SHOPS_UNIQUE_REPOINT_HEADER)
            .execute(&mut *tx)
            .await?;
        sqlx::query(sql_queries::MIGRATE_SHOPS_UNIQUE_REPOINT_RECURRING)
            .execute(&mut *tx)
            .await?;

        // 2. Drop the duplicate SHOPS rows.
        sqlx::query(sql_queries::MIGRATE_SHOPS_UNIQUE_DELETE_DUPLICATES)
            .execute(&mut *tx)
            .await?;

        // 3. Create the unique index that will refuse future duplicates.
        sqlx::query(sql_queries::MIGRATE_SHOPS_UNIQUE_CREATE_INDEX)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Remove category rows (CATEGORY1/2/3 + *_I18N) whose user no longer
    /// exists. User deletes before latent-audit M3 left them behind, and
    /// since USER_ID is assigned as MAX + 1 a later user could reuse the id
    /// and inherit them. Idempotent; a no-op once no orphans remain.
    pub async fn cleanup_orphan_user_categories(&self) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        for sql in sql_queries::ORPHAN_USER_CATEGORIES_DELETE {
            sqlx::query(sql).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Fable-5 review #11 — SHOPS was missing `ON DELETE CASCADE` on
    /// its `USER_ID` FK, so deleting a user with SHOPS rows failed
    /// with `FOREIGN KEY constraint failed` and rolled the whole
    /// DELETE back. SQLite has no `ALTER TABLE ADD FOREIGN KEY`, so
    /// we recreate the table with the CASCADE clause and copy every
    /// row across.
    ///
    /// Idempotent — a probe against `pragma_foreign_key_list('SHOPS')`
    /// returns early when the CASCADE FK is already present (fresh
    /// installs and DBs that already ran this migration).
    ///
    /// FK enforcement is disabled for the duration of the recreate
    /// because DROP TABLE on a table that other tables reference
    /// (`TRANSACTIONS_HEADER.SHOP_ID`, `RECURRING_RULES.SHOP_ID`)
    /// would otherwise trigger the parent-check. `PRAGMA
    /// foreign_key_check` runs once before the recreate and once
    /// inside the transaction before COMMIT; only violations that the
    /// recreate added fail the migration, and they roll it back.
    /// Violations that were already in the DB (for example detail rows
    /// whose header was deleted long ago) are not this migration's to
    /// fix, so they no longer stop the app from starting. The
    /// connection is acquired once and used for every step so the
    /// `PRAGMA foreign_keys` toggle stays within scope (it is
    /// per-connection).
    pub async fn migrate_shops_user_id_cascade(&self) -> Result<(), sqlx::Error> {
        use sqlx::{Acquire, Executor};

        let has_cascade: i64 = sqlx::query_scalar(sql_queries::SHOPS_HAS_USER_CASCADE_FK)
            .fetch_one(&self.pool)
            .await?;
        if has_cascade > 0 {
            return Ok(());
        }

        let mut connection = self.pool.acquire().await?;

        // Baseline taken before anything changes, so the check below
        // can tell violations the recreate added from ones already here.
        let before = fetch_fk_violations(&mut connection).await?;

        // Turn FKs off on THIS connection so the recreate doesn't trip
        // the parent-check when we DROP the old SHOPS table.
        connection.execute(sql_queries::PRAGMA_FOREIGN_KEYS_OFF).await?;

        // Run the migration body inside an async block so we can
        // capture its Result and always run the FK-restore step —
        // even on failure. CodeRabbit on #128: without this, an
        // error inside the `tx.commit()` chain would return early
        // via `?` and the connection would go back to the pool with
        // `foreign_keys = OFF`, silently disabling cascade deletes
        // for whichever caller borrowed it next. Same shape as
        // `migrate_transactions_detail_table`.
        let migration = async {
            let mut tx = connection.begin().await?;
            tx.execute(sql_queries::MIGRATE_SHOPS_CASCADE_CREATE_NEW_TABLE).await?;
            tx.execute(sql_queries::MIGRATE_SHOPS_CASCADE_COPY_ROWS).await?;
            tx.execute(sql_queries::MIGRATE_SHOPS_CASCADE_DROP_OLD_TABLE).await?;
            tx.execute(sql_queries::MIGRATE_SHOPS_CASCADE_RENAME_TABLE).await?;
            tx.execute(sql_queries::MIGRATE_SHOPS_CASCADE_CREATE_USER_ORDER_INDEX).await?;
            // Re-create the manually-named unique index too, in case
            // any caller looked it up by name. `IF NOT EXISTS` is
            // safe because the inline `UNIQUE` on the new table
            // already gave us the constraint via an auto-index; this
            // is a friendlier alias.
            tx.execute(sql_queries::MIGRATE_SHOPS_UNIQUE_CREATE_INDEX).await?;

            // Checked before COMMIT so a botched copy is rolled back
            // (dropping `tx` without committing) instead of being
            // reported after it is already saved.
            let after = fetch_fk_violations(&mut tx).await?;
            let added = new_fk_violations(&before, &after);
            if let Some(first) = added.first() {
                return Err(sqlx::Error::Protocol(format!(
                    "SHOPS CASCADE migration would add {} foreign-key violations \
                     (first: {} row {} -> {}); rolled back",
                    added.len(),
                    first.table,
                    first.rowid.map_or_else(|| "?".to_string(), |id| id.to_string()),
                    first.parent,
                )));
            }

            tx.commit().await?;
            Ok::<(), sqlx::Error>(())
        }
        .await;

        // Restore FK on the SAME connection regardless of the
        // migration outcome; otherwise a mid-migration failure would
        // return a FK-off connection to the pool.
        let restore = sqlx::query(sql_queries::PRAGMA_FOREIGN_KEYS_ON)
            .execute(&mut *connection)
            .await;

        // Now propagate the primary result first, then any restore
        // failure. If both fail, the migration error wins — it's the
        // one the caller needs to reason about first.
        migration?;
        restore?;

        Ok(())
    }

    /// Create new tables for v2.1.0 (idempotent via IF NOT EXISTS).
    async fn create_recurring_tables(&self) -> Result<(), sqlx::Error> {
        sqlx::query(sql_queries::CREATE_RECURRING_RULES_TABLE)
            .execute(&self.pool)
            .await?;
        sqlx::query(sql_queries::CREATE_RECURRING_RULE_DETAILS_TABLE)
            .execute(&self.pool)
            .await?;
        sqlx::query(sql_queries::CREATE_HOLIDAYS_STANDARD_TABLE)
            .execute(&self.pool)
            .await?;
        sqlx::query(sql_queries::CREATE_HOLIDAYS_USER_CUSTOM_TABLE)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Ensure AMOUNT_INCLUDING_TAX column exists in TRANSACTIONS_DETAIL table
    async fn ensure_amount_including_tax_column(&self) -> Result<(), sqlx::Error> {
        let has_column: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info('TRANSACTIONS_DETAIL') WHERE name = 'AMOUNT_INCLUDING_TAX'"
        )
        .fetch_one(&self.pool)
        .await?;

        if has_column == 0 {
            sqlx::query("ALTER TABLE TRANSACTIONS_DETAIL ADD COLUMN AMOUNT_INCLUDING_TAX INTEGER")
                .execute(&self.pool)
                .await?;
        }

        Ok(())
    }

    /// Repair headers whose category1 disagrees with their details — left by
    /// changing a header's category1 after details were entered, which
    /// update_transaction_header now refuses (latent-audit M2). The details'
    /// category2/3 belong to their category1, so the header is set back to
    /// the details' category1, and its account moves to the side that
    /// category uses (expense: FROM, income: TO). Headers whose details mix
    /// category1 values are left alone, and so are headers whose details are
    /// a transfer: an income / expense header holds only one account, and a
    /// transfer needs both. A no-op once nothing disagrees.
    async fn repair_header_category1_mismatch(&self) -> Result<(), sqlx::Error> {
        let rows: Vec<(i64, String, String, String, String)> =
            sqlx::query_as(sql_queries::TRANSACTION_HEADERS_WITH_CATEGORY1_MISMATCH)
                .fetch_all(&self.pool)
                .await?;
        if rows.is_empty() {
            return Ok(());
        }

        let mut tx = self.pool.begin().await?;
        for (transaction_id, header_category1, from_account, to_account, detail_category1) in rows {
            let Some((from_account, to_account)) = accounts_for_category1_change(
                &header_category1,
                &detail_category1,
                from_account,
                to_account,
            ) else {
                continue;
            };
            sqlx::query(sql_queries::TRANSACTION_HEADER_SET_CATEGORY1_AND_ACCOUNTS)
                .bind(&detail_category1)
                .bind(&from_account)
                .bind(&to_account)
                .bind(transaction_id)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await
    }

    /// Backfill `AMOUNT_INCLUDING_TAX` so every detail row carries its
    /// tax-included price. `AMOUNT` has always been tax-excluded, so the
    /// header total / aggregation for tax-included headers can then sum
    /// `AMOUNT_INCLUDING_TAX` directly. A no-op once every row is filled.
    async fn backfill_amount_including_tax(&self) -> Result<(), sqlx::Error> {
        sqlx::query(sql_queries::TRANSACTION_DETAIL_BACKFILL_AMOUNT_INCLUDING_TAX)
            .bind(crate::consts::TAX_ROUND_HALF_UP)
            .bind(crate::consts::TAX_ROUND_UP)
            .bind(crate::consts::TAX_ROUND_HALF_UP)
            .bind(crate::consts::TAX_ROUND_UP)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

/// Move a header's account to the side its new category1 uses: an expense
/// spends from FROM, an income arrives in TO. The side a category does not
/// use is the NONE account. `None` when the accounts cannot be derived:
/// becoming a transfer needs both accounts, which a header that was an
/// income / expense never had.
fn accounts_for_category1_change(
    old_category1: &str,
    new_category1: &str,
    from_account: String,
    to_account: String,
) -> Option<(String, String)> {
    match (old_category1, new_category1) {
        ("INCOME", "EXPENSE") => Some((to_account, NONE_ACCOUNT_CODE.to_string())),
        ("EXPENSE", "INCOME") => Some((NONE_ACCOUNT_CODE.to_string(), from_account)),
        ("TRANSFER", "EXPENSE") => Some((from_account, NONE_ACCOUNT_CODE.to_string())),
        ("TRANSFER", "INCOME") => Some((NONE_ACCOUNT_CODE.to_string(), to_account)),
        (_, "TRANSFER") => None,
        _ => Some((from_account, to_account)),
    }
}

/// The app's data directory, `~/.kakeibon`.
pub fn get_data_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());

    PathBuf::from(home).join(DB_DIR_NAME)
}

/// The single database of versions before per-user encryption.
pub fn get_db_path() -> PathBuf {
    get_data_dir().join(DB_FILE_NAME)
}

pub fn get_common_db_path() -> PathBuf {
    get_data_dir().join(COMMON_DB_FILE_NAME)
}

/// One row of `PRAGMA foreign_key_check`: the child table, the child
/// row's rowid (NULL for WITHOUT ROWID tables), the parent table and
/// the index of the FK within the child table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FkViolation {
    table: String,
    rowid: Option<i64>,
    parent: String,
    fkid: i64,
}

async fn fetch_fk_violations(
    connection: &mut sqlx::SqliteConnection,
) -> Result<Vec<FkViolation>, sqlx::Error> {
    use sqlx::Row;

    let rows = sqlx::query(sql_queries::PRAGMA_FOREIGN_KEY_CHECK)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| {
            Ok(FkViolation {
                table: row.try_get("table")?,
                rowid: row.try_get("rowid")?,
                parent: row.try_get("parent")?,
                fkid: row.try_get("fkid")?,
            })
        })
        .collect()
}

/// Violations in `after` that were not already in `before`, in the
/// order of `after`. Each row in `before` cancels at most one equal row
/// in `after`. A count map keeps this linear, since an old DB can hold
/// many violations and this runs while the write transaction is open.
fn new_fk_violations(before: &[FkViolation], after: &[FkViolation]) -> Vec<FkViolation> {
    let mut remaining: HashMap<&FkViolation, usize> = HashMap::new();
    for v in before {
        *remaining.entry(v).or_insert(0) += 1;
    }
    after
        .iter()
        .filter(|v| match remaining.get_mut(v) {
            Some(count) if *count > 0 => {
                *count -= 1;
                false
            }
            _ => true,
        })
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "unit_tests/db.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/db.rs"]
mod latent_audit;

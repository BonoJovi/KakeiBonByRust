//! Aggregation service for financial reporting and analysis
//!
//! This module provides type-safe aggregation functionality using Enums
//! to prevent invalid SQL generation at compile time.

use chrono::{Datelike, NaiveDate};
use sqlx::SqlitePool;

use crate::services::period::{monthly_period_bounds, yearly_period_bounds};
use crate::consts::{MAX_YEAR, MIN_YEAR, NO_DETAILS_GROUP_KEY};
pub use crate::types::aggregation::{BindValue, DateFilter, AmountFilter, CategoryFilter, WeekStart, GroupBy, OrderField, SortOrder, AggregationFilter, AggregationRequest, AggregationResult, AggregationError};

mod sql;
pub use sql::{build_where_clause, build_query};
mod request;
pub use request::{monthly_aggregation, daily_aggregation, period_aggregation, weekly_aggregation, weekly_aggregation_by_date, yearly_aggregation, monthly_aggregation_by_category, monthly_aggregation_by_amount, monthly_aggregation_sorted, monthly_aggregation_full};

// =============================================================================
// Bind Values (PR5, Fable-5 #25)
// =============================================================================

impl From<i64> for BindValue {
    fn from(v: i64) -> Self {
        BindValue::I64(v)
    }
}

impl From<&str> for BindValue {
    fn from(v: &str) -> Self {
        BindValue::Str(v.to_string())
    }
}

impl From<String> for BindValue {
    fn from(v: String) -> Self {
        BindValue::Str(v)
    }
}

/// Bind every value in `binds` onto `query` in order. Kept as a small
/// helper (rather than a trait extension) so both `query` and `query_as`
/// call sites can lean on the same code path without generic gymnastics.
fn bind_all<'q, T>(
    mut query: sqlx::query::QueryAs<'q, sqlx::Sqlite, T, sqlx::sqlite::SqliteArguments<'q>>,
    binds: Vec<BindValue>,
) -> sqlx::query::QueryAs<'q, sqlx::Sqlite, T, sqlx::sqlite::SqliteArguments<'q>>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::sqlite::SqliteRow>,
{
    for value in binds {
        query = match value {
            BindValue::I64(v) => query.bind(v),
            BindValue::Str(v) => query.bind(v),
        };
    }
    query
}

// =============================================================================
// Filter Enums
// =============================================================================

impl DateFilter {
    /// Generate SQL fragment + bind values for date filtering. PR5
    /// (Fable-5 #25): dates now bind rather than interpolate. The wire
    /// format is still `YYYY-MM-DD` so SQLite's `DATE()` comparison works
    /// against the header's `'YYYY-MM-DD HH:MM:SS'` timestamp exactly as
    /// before.
    pub fn to_sql_parts(&self) -> (String, Vec<BindValue>) {
        match self {
            DateFilter::From(date) => (
                "DATE(th.TRANSACTION_DATE) >= ?".to_string(),
                vec![BindValue::Str(date.format("%Y-%m-%d").to_string())],
            ),
            DateFilter::To(date) => (
                "DATE(th.TRANSACTION_DATE) <= ?".to_string(),
                vec![BindValue::Str(date.format("%Y-%m-%d").to_string())],
            ),
            DateFilter::Between(from, to) => (
                "DATE(th.TRANSACTION_DATE) BETWEEN ? AND ?".to_string(),
                vec![
                    BindValue::Str(from.format("%Y-%m-%d").to_string()),
                    BindValue::Str(to.format("%Y-%m-%d").to_string()),
                ],
            ),
            DateFilter::Exact(date) => (
                "DATE(th.TRANSACTION_DATE) = ?".to_string(),
                vec![BindValue::Str(date.format("%Y-%m-%d").to_string())],
            ),
        }
    }
}

impl AmountFilter {
    /// Generate SQL fragment + bind values for amount filtering.
    /// `AmountFilter::None` returns an empty tuple.
    pub fn to_sql_parts(&self) -> (String, Vec<BindValue>) {
        match self {
            AmountFilter::GreaterThan(amount) => (
                "th.TOTAL_AMOUNT >= ?".to_string(),
                vec![BindValue::I64(*amount)],
            ),
            AmountFilter::LessThan(amount) => (
                "th.TOTAL_AMOUNT <= ?".to_string(),
                vec![BindValue::I64(*amount)],
            ),
            AmountFilter::Between(min, max) => (
                "th.TOTAL_AMOUNT BETWEEN ? AND ?".to_string(),
                vec![BindValue::I64(*min), BindValue::I64(*max)],
            ),
            AmountFilter::Exact(amount) => (
                "th.TOTAL_AMOUNT = ?".to_string(),
                vec![BindValue::I64(*amount)],
            ),
            AmountFilter::None => (String::new(), Vec::new()),
        }
    }

    /// Check if the filter has any condition
    pub fn has_condition(&self) -> bool {
        !matches!(self, AmountFilter::None)
    }
}

impl CategoryFilter {
    /// Generate SQL fragment + bind values for category filtering.
    ///
    /// PR5 (Fable-5 #25): category codes bind rather than interpolate
    /// through the old `escape_sql_literal` helper.
    ///
    /// PR6 (Fable-5 #17): `Category2` and `Category3` now reference
    /// `td.CATEGORY{2,3}_CODE` because those columns live on
    /// `TRANSACTIONS_DETAIL`, not `TRANSACTIONS_HEADER`. The old shape
    /// (`th.CATEGORY2_CODE`) matched no existing column and would have
    /// crashed with `no such column` the first time the drilldown UI
    /// wired the filter through — see also the injection-safety pin in
    /// tests which switched to `Category1` for exactly that reason.
    ///
    /// Callers: `Category2`/`Category3` filters are only valid when
    /// the surrounding query joins `TRANSACTIONS_DETAIL td` — i.e. inside
    /// `build_detail_query` (`GroupBy::Category2/3/Product`). Applying
    /// them to a header-only query (`GroupBy::Category1/Shop/Date`) or
    /// to `build_account_aggregation_query` will still fail with
    /// `no such column: td.*`; that surfaces the misuse fast rather
    /// than silently returning the wrong rows.
    pub fn to_sql_parts(&self) -> (String, Vec<BindValue>) {
        match self {
            CategoryFilter::Category1(category1) => (
                "th.CATEGORY1_CODE = ?".to_string(),
                vec![BindValue::Str(category1.clone())],
            ),
            CategoryFilter::Category2(category1, category2) => (
                "td.CATEGORY1_CODE = ? AND td.CATEGORY2_CODE = ?".to_string(),
                vec![BindValue::Str(category1.clone()), BindValue::Str(category2.clone())],
            ),
            CategoryFilter::Category3(category1, category2, category3) => (
                "td.CATEGORY1_CODE = ? AND td.CATEGORY2_CODE = ? AND td.CATEGORY3_CODE = ?"
                    .to_string(),
                vec![
                    BindValue::Str(category1.clone()),
                    BindValue::Str(category2.clone()),
                    BindValue::Str(category3.clone()),
                ],
            ),
            CategoryFilter::None => (String::new(), Vec::new()),
        }
    }

    /// Check if the filter has any condition
    pub fn has_condition(&self) -> bool {
        !matches!(self, CategoryFilter::None)
    }
}

// =============================================================================
// Aggregation Axis Enums
// =============================================================================

impl GroupBy {
    /// Generate SELECT clause fields for grouping. Called only from
    /// `build_header_query`, which the top-level dispatcher
    /// `build_query` only reaches for `Category1` / `Shop` / `Date` —
    /// `Category2` / `Category3` / `Product` go through
    /// `build_detail_query::build_detail_group_pieces` and `Account`
    /// goes through `build_account_aggregation_query`. The four dead
    /// arms panic with `unreachable!()` (PR10, Fable-5 #33) so a future
    /// caller that reroutes them to `build_header_query` fails loudly
    /// instead of assembling wrong SQL against non-existent columns.
    pub fn to_select_clause(&self) -> String {
        match self {
            GroupBy::Category1 => {
                "th.CATEGORY1_CODE as group_key, \
                 COALESCE(c1i.CATEGORY1_NAME_I18N, c1.CATEGORY1_NAME) as group_name"
                    .to_string()
            }
            GroupBy::Shop => {
                // Fable-5 review #22 — the previous form baked `'指定なし'`
                // into the SQL as the SHOP-not-set fallback, so the
                // aggregation banner rendered Japanese even on the
                // English UI. Return an empty string instead and let
                // the frontend swap it for `i18n.t('common.unspecified')`
                // in `aggregation-common.js::renderResults`.
                "CAST(COALESCE(th.SHOP_ID, 0) AS TEXT) as group_key, \
                 COALESCE(s.SHOP_NAME, '') as group_name"
                    .to_string()
            }
            GroupBy::Date => {
                "DATE(th.TRANSACTION_DATE) as group_key, \
                 DATE(th.TRANSACTION_DATE) as group_name"
                    .to_string()
            }
            GroupBy::Category2
            | GroupBy::Category3
            | GroupBy::Product
            | GroupBy::Account => unreachable!(
                "to_select_clause is only called from build_header_query \
                 (Category1/Shop/Date); {:?} must go through its dedicated \
                 builder — build_detail_query for Category2/3/Product, \
                 build_account_aggregation_query for Account.",
                self
            ),
        }
    }

    /// Generate GROUP BY clause. Same reachability contract as
    /// [`to_select_clause`]: only Category1/Shop/Date land here from
    /// production. PR10 (Fable-5 #33).
    pub fn to_group_by_clause(&self) -> String {
        match self {
            GroupBy::Category1 => "th.CATEGORY1_CODE".to_string(),
            GroupBy::Shop => "COALESCE(th.SHOP_ID, 0)".to_string(),
            GroupBy::Date => "DATE(th.TRANSACTION_DATE)".to_string(),
            GroupBy::Category2
            | GroupBy::Category3
            | GroupBy::Product
            | GroupBy::Account => unreachable!(
                "to_group_by_clause is only called from build_header_query \
                 (Category1/Shop/Date); {:?} must go through its dedicated \
                 builder.",
                self
            ),
        }
    }

}

// =============================================================================
// Sort Enums
// =============================================================================

impl OrderField {
    /// Generate ORDER BY field
    pub fn to_order_by_field(&self) -> String {
        match self {
            OrderField::TransactionDate => "group_key".to_string(),
            OrderField::Amount => "total_amount".to_string(),
            OrderField::CategoryName => "group_name".to_string(),
            OrderField::ShopName => "group_name".to_string(),
            OrderField::Count => "count".to_string(),
            OrderField::GroupKey => "group_key".to_string(),
        }
    }
}

impl SortOrder {
    /// Generate SQL sort direction
    pub fn to_sql(&self) -> &'static str {
        match self {
            SortOrder::Asc => "ASC",
            SortOrder::Desc => "DESC",
        }
    }
}

// =============================================================================
// Composite Structures
// =============================================================================

impl AggregationFilter {
    /// Create a new aggregation filter with only date filter
    pub fn new(date: DateFilter) -> Self {
        Self {
            date,
            amount: None,
            category: None,
            shop_id: None,
            include_scheduled: false,
        }
    }

    /// Set include_scheduled filter
    #[allow(dead_code)]
    pub fn with_include_scheduled(mut self, include_scheduled: bool) -> Self {
        self.include_scheduled = include_scheduled;
        self
    }

    /// Set amount filter (used in tests)
    #[allow(dead_code)]
    pub fn with_amount(mut self, amount: AmountFilter) -> Self {
        self.amount = Some(amount);
        self
    }

    /// Set category filter (used in tests)
    #[allow(dead_code)]
    pub fn with_category(mut self, category: CategoryFilter) -> Self {
        self.category = Some(category);
        self
    }

    /// Set shop ID filter (used in tests)
    #[allow(dead_code)]
    pub fn with_shop(mut self, shop_id: i64) -> Self {
        self.shop_id = Some(shop_id);
        self
    }
}

impl AggregationRequest {
    /// Create a new aggregation request
    pub fn new(
        user_id: i64,
        filter: AggregationFilter,
        group_by: GroupBy,
    ) -> Self {
        Self {
            user_id,
            filter,
            group_by,
            order_by: OrderField::Amount,
            sort_order: SortOrder::Desc,
            limit: None,
        }
    }

    /// Set sort order
    pub fn with_sort(mut self, order_by: OrderField, sort_order: SortOrder) -> Self {
        self.order_by = order_by;
        self.sort_order = sort_order;
        self
    }

    /// Set result limit (used in tests)
    #[allow(dead_code)]
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

// =============================================================================
// Query Execution Functions
// =============================================================================

/// Execute aggregation query and return results
///
/// # Security Note
/// This function performs read-only statistical aggregation (SUM, COUNT, AVG)
/// on transaction data. The data read includes:
/// - Transaction amounts (not considered sensitive - business data only)
/// - Category codes and names
/// - Shop IDs and names
/// - Transaction dates
///
/// Sensitive data (passwords, encryption keys) are NOT accessed by this function.
/// User passwords are stored separately with Argon2 hashing.
/// Personal data encryption (AES-256-GCM) is handled in a separate module.
pub async fn execute_aggregation(
    pool: &SqlitePool,
    request: &AggregationRequest,
    lang: &str,
) -> Result<Vec<AggregationResult>, String> {
    let (sql, binds) = build_query(request, lang);

    let query = sqlx::query_as::<_, AggregationResult>(&sql);
    bind_all(query, binds)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Failed to execute aggregation query: {}", e))
}

/// Execute monthly aggregation and return results
///
/// Convenience function that combines monthly_aggregation and execute_aggregation.
///
/// # Arguments
/// * `pool` - Database connection pool
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `lang` - Language code for localized names
/// v2.4.0 以降、lib.rs の monthly 集計 command は `monthly_bounds_with_shift_for`
/// 経由で `execute_period_aggregation` を呼ぶようになり、本関数は未使用。
/// ビルダー (monthly_aggregation) のテスト経路と整合性を保つため残置。
#[allow(dead_code)]
pub async fn execute_monthly_aggregation(
    pool: &SqlitePool,
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    lang: &str,
    include_scheduled: bool,
) -> Result<Vec<AggregationResult>, String> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)
        .map_err(|e| e.to_string())?;
    request.filter.include_scheduled = include_scheduled;

    execute_aggregation(pool, &request, lang).await
}

/// Execute daily aggregation and return results
pub async fn execute_daily_aggregation(
    pool: &SqlitePool,
    user_id: i64,
    date: NaiveDate,
    group_by: GroupBy,
    lang: &str,
    include_scheduled: bool,
) -> Result<Vec<AggregationResult>, String> {
    let mut request = daily_aggregation(user_id, date, group_by)
        .map_err(|e| e.to_string())?;
    request.filter.include_scheduled = include_scheduled;

    execute_aggregation(pool, &request, lang).await
}

/// Execute period aggregation and return results
pub async fn execute_period_aggregation(
    pool: &SqlitePool,
    user_id: i64,
    start_date: NaiveDate,
    end_date: NaiveDate,
    group_by: GroupBy,
    lang: &str,
    include_scheduled: bool,
) -> Result<Vec<AggregationResult>, String> {
    let mut request = period_aggregation(user_id, start_date, end_date, group_by)
        .map_err(|e| e.to_string())?;
    request.filter.include_scheduled = include_scheduled;

    execute_aggregation(pool, &request, lang).await
}

/// Execute weekly aggregation and return results
pub async fn execute_weekly_aggregation(
    pool: &SqlitePool,
    user_id: i64,
    year: i32,
    week: u32,
    week_start: WeekStart,
    group_by: GroupBy,
    lang: &str,
    include_scheduled: bool,
) -> Result<Vec<AggregationResult>, String> {
    let mut request = weekly_aggregation(user_id, year, week, week_start, group_by)
        .map_err(|e| e.to_string())?;
    request.filter.include_scheduled = include_scheduled;

    execute_aggregation(pool, &request, lang).await
}

/// Execute weekly aggregation by reference date and return results
pub async fn execute_weekly_aggregation_by_date(
    pool: &SqlitePool,
    user_id: i64,
    reference_date: NaiveDate,
    week_start: WeekStart,
    group_by: GroupBy,
    lang: &str,
    include_scheduled: bool,
) -> Result<Vec<AggregationResult>, String> {
    let mut request = weekly_aggregation_by_date(user_id, reference_date, week_start, group_by)
        .map_err(|e| e.to_string())?;
    request.filter.include_scheduled = include_scheduled;

    execute_aggregation(pool, &request, lang).await
}

/// Execute yearly aggregation and return results
pub async fn execute_yearly_aggregation(
    pool: &SqlitePool,
    user_id: i64,
    year: i32,
    start_month: u32,
    start_day: u32,
    group_by: GroupBy,
    lang: &str,
    include_scheduled: bool,
) -> Result<Vec<AggregationResult>, String> {
    let mut request = yearly_aggregation(user_id, year, start_month, start_day, group_by)
        .map_err(|e| e.to_string())?;
    request.filter.include_scheduled = include_scheduled;

    execute_aggregation(pool, &request, lang).await
}

/// Execute monthly aggregation with category filter
/// v2.4.0 以降、lib.rs では未使用 (`monthly_bounds_with_shift_for` + period builder 経由)。
#[allow(dead_code)]
pub async fn execute_monthly_aggregation_by_category(
    pool: &SqlitePool,
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    category_filter: CategoryFilter,
    lang: &str,
    include_scheduled: bool,
) -> Result<Vec<AggregationResult>, String> {
    let mut request = monthly_aggregation_by_category(user_id, year, month, start_day, group_by, category_filter)
        .map_err(|e| e.to_string())?;
    request.filter.include_scheduled = include_scheduled;

    execute_aggregation(pool, &request, lang).await
}

// =============================================================================
// Validation Errors
// =============================================================================

impl std::fmt::Display for AggregationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AggregationError::InvalidYear(year) => {
                write!(f, "Invalid year: {}. Year must be between {} and {}.", year, MIN_YEAR, MAX_YEAR)
            }
            AggregationError::InvalidMonth(month) => {
                write!(f, "Invalid month: {}. Month must be between 1 and 12.", month)
            }
            AggregationError::InvalidDateRange { start, end } => {
                write!(f, "Invalid date range: {} to {}. Start date must be before end date.", start, end)
            }
            AggregationError::InvalidDay { year, month, day } => {
                write!(f, "Invalid day {} for {}-{:02}", day, year, month)
            }
            AggregationError::InvalidStartDay(day) => {
                write!(f, "Invalid period start day: {}. Must be between 1 and 31.", day)
            }
            AggregationError::InvalidStartMonth(month) => {
                write!(f, "Invalid period start month: {}. Must be between 1 and 12.", month)
            }
        }
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
#[path = "unit_tests/aggregation.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/aggregation.rs"]
mod latent_audit;

//! Aggregation service for financial reporting and analysis
//!
//! This module provides type-safe aggregation functionality using Enums
//! to prevent invalid SQL generation at compile time.

use chrono::{Datelike, NaiveDate};
use sqlx::SqlitePool;

use crate::services::period::{monthly_period_bounds, yearly_period_bounds};
pub use crate::types::aggregation::{BindValue, DateFilter, AmountFilter, CategoryFilter, WeekStart, GroupBy, OrderField, SortOrder, AggregationFilter, AggregationRequest, AggregationResult, AggregationError};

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
            CategoryFilter::Category1(cat1) => (
                "th.CATEGORY1_CODE = ?".to_string(),
                vec![BindValue::Str(cat1.clone())],
            ),
            CategoryFilter::Category2(cat1, cat2) => (
                "td.CATEGORY1_CODE = ? AND td.CATEGORY2_CODE = ?".to_string(),
                vec![BindValue::Str(cat1.clone()), BindValue::Str(cat2.clone())],
            ),
            CategoryFilter::Category3(cat1, cat2, cat3) => (
                "td.CATEGORY1_CODE = ? AND td.CATEGORY2_CODE = ? AND td.CATEGORY3_CODE = ?"
                    .to_string(),
                vec![
                    BindValue::Str(cat1.clone()),
                    BindValue::Str(cat2.clone()),
                    BindValue::Str(cat3.clone()),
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
// SQL Generation Functions
// =============================================================================

/// Build WHERE clause from aggregation filter. Returns the parameterized
/// SQL fragment (with `?` placeholders) and the ordered list of bind
/// values the caller must feed to sqlx before `fetch_all`. PR5 (Fable-5
/// #25).
pub fn build_where_clause(user_id: i64, filter: &AggregationFilter) -> (String, Vec<BindValue>) {
    let mut conditions: Vec<String> = Vec::new();
    let mut binds: Vec<BindValue> = Vec::new();

    conditions.push("th.USER_ID = ?".to_string());
    binds.push(BindValue::I64(user_id));

    let (date_sql, date_binds) = filter.date.to_sql_parts();
    conditions.push(date_sql);
    binds.extend(date_binds);

    // Exclude TRANSFER from category-based aggregations (always results in 0)
    conditions.push("th.CATEGORY1_CODE != 'TRANSFER'".to_string());

    // Exclude scheduled transactions by default
    if !filter.include_scheduled {
        conditions.push("th.IS_SCHEDULED = 0".to_string());
    }

    // Leave out both rows of every cancelled pair (an expense cancelled as a
    // whole and its refund). Filtered row by row here, so a group's count
    // and amounts always drop together.
    conditions.push(crate::sql_queries::AGGREGATION_EXCLUDE_CANCELLED.to_string());

    // Add amount filter if present
    if let Some(ref amount) = filter.amount {
        if amount.has_condition() {
            let (sql, more) = amount.to_sql_parts();
            conditions.push(sql);
            binds.extend(more);
        }
    }

    // Add category filter if present
    if let Some(ref category) = filter.category {
        if category.has_condition() {
            let (sql, more) = category.to_sql_parts();
            conditions.push(sql);
            binds.extend(more);
        }
    }

    // Add shop filter if present
    if let Some(shop_id) = filter.shop_id {
        conditions.push("th.SHOP_ID = ?".to_string());
        binds.push(BindValue::I64(shop_id));
    }

    (conditions.join(" AND "), binds)
}

/// Build complete aggregation SQL query
/// Dispatch to the appropriate query builder based on the grouping.
///
/// - `Account` uses a UNION ALL shape because EXPENSE/INCOME/TRANSFER each
///   touch a different account column. Handled by `build_account_aggregation_query`.
/// - `Category2`, `Category3`, and `Product` group by a column that lives on
///   `TRANSACTIONS_DETAIL`, so the query has to walk the detail rows. These go
///   through `build_detail_query`, which protects against the row-multiplication
///   that comes from joining detail and naively summing `th.TOTAL_AMOUNT`.
/// - Everything else (`Category1`, `Shop`, `Date`) groups on header columns and
///   never joins detail, so the simpler `build_header_query` shape is correct.
pub fn build_query(request: &AggregationRequest, lang: &str) -> (String, Vec<BindValue>) {
    match request.group_by {
        GroupBy::Account => build_account_aggregation_query(request),
        GroupBy::Category2 | GroupBy::Category3 | GroupBy::Product => {
            build_detail_query(request, lang)
        }
        GroupBy::Category1 | GroupBy::Shop | GroupBy::Date => {
            build_header_query(request, lang)
        }
    }
}

/// Build the aggregation query for header-level groupings (`Category1`, `Shop`,
/// `Date`). Sums `th.TOTAL_AMOUNT` directly because no detail join takes place.
/// Bind order: joins-binds (lang) → where-binds (user_id, date, [amount], [category], [shop_id]) → [limit].
fn build_header_query(request: &AggregationRequest, lang: &str) -> (String, Vec<BindValue>) {
    let select_clause = request.group_by.to_select_clause();
    let group_by_clause = request.group_by.to_group_by_clause();
    let (where_clause, where_binds) = build_where_clause(request.user_id, &request.filter);
    let order_field = request.order_by.to_order_by_field();
    let sort_order = request.sort_order.to_sql();

    let (joins, join_binds) = build_join_clauses(&request.group_by, request.user_id, lang);

    let mut sql = format!(
        r#"
SELECT
    {},
    SUM(
        CASE
            WHEN th.CATEGORY1_CODE = 'EXPENSE' THEN -th.TOTAL_AMOUNT
            WHEN th.CATEGORY1_CODE = 'INCOME' THEN th.TOTAL_AMOUNT
            WHEN th.CATEGORY1_CODE = 'TRANSFER' THEN 0
            ELSE th.TOTAL_AMOUNT
        END
    ) as total_amount,
    COUNT(*) as count,
    CAST(AVG(
        CASE
            WHEN th.CATEGORY1_CODE = 'EXPENSE' THEN -th.TOTAL_AMOUNT
            WHEN th.CATEGORY1_CODE = 'INCOME' THEN th.TOTAL_AMOUNT
            WHEN th.CATEGORY1_CODE = 'TRANSFER' THEN 0
            ELSE th.TOTAL_AMOUNT
        END
    ) AS INTEGER) as avg_amount
FROM TRANSACTIONS_HEADER th
{}
WHERE {}
GROUP BY {}
ORDER BY {} {}
"#,
        select_clause, joins, where_clause, group_by_clause, order_field, sort_order
    );

    let mut binds = join_binds;
    binds.extend(where_binds);

    if let Some(limit) = request.limit {
        sql.push_str("LIMIT ?");
        binds.push(BindValue::I64(limit as i64));
    }

    (sql, binds)
}

/// Build the aggregation query for detail-level groupings (`Category2`,
/// `Category3`, `Product`).
///
/// The query has three layers, each with a distinct responsibility:
///
/// 1. **Innermost** — for every `(transaction × group_key × tax_rate ×
///    rounding_type)` combination, sums the pre-tax amounts that need a tax
///    calculation (`pretax_sum`) separately from the amounts that are already
///    integer-final (`already_included_sum`). The split lets us avoid the
///    "one rounding per detail row" error accumulation that the previous
///    `SUM(th.TOTAL_AMOUNT)` shape produced when it was joined to detail.
/// 2. **Middle** — applies the transaction's `TAX_ROUNDING_TYPE` exactly once
///    per `(transaction, group, tax_rate)` slice: the pre-tax sum is grossed
///    up by `(100 + tax_rate)/100` and rounded according to the chosen mode,
///    then added to the already-included sum, then signed by `CATEGORY1_CODE`.
///    The output is an integer `signed_amount` per slice.
/// 3. **Outer** — groups the integer slices by `(group_key, group_name)` and
///    sums them. No further rounding happens here, so cross-transaction
///    aggregation is exact.
///
/// The amount classification follows the header, because `AMOUNT` is always
/// tax-excluded (owner decision 2026-09-26):
///
/// - Tax-included header (`TAX_INCLUDED_TYPE == TAX_INCLUDED = 0`): each
///   row contributes its own tax-included price, `AMOUNT_INCLUDING_TAX`
///   (derived from `AMOUNT` + `TAX_RATE` when the column is missing).
/// - Tax-excluded header: each row's `AMOUNT` is pre-tax and grossed up
///   once per tax rate.
///
/// This matches the authoritative Rust classifier in
/// `services::transaction::calculate_recommended_total_with_settings`.
/// It supersedes the Fable-5 #3 reading ("tax-included header ⇒ AMOUNT is
/// tax-included"), which under-reported tax-included details by their tax
/// (latent-audit H5).
///
/// The two branches remain exhaustive complements so no row silently
/// drops out of both sums.
/// Group key of the Category2 / Category3 / Product group that holds headers
/// without details (latent-audit M10).
pub const NO_DETAILS_GROUP_KEY: &str = "__NO_DETAILS__";

/// Category2 / Category3 / Product aggregation. Tax is rounded per
/// (transaction × group × tax rate) slice, while the header total rounds once
/// per (transaction × tax rate), so when one transaction is split across
/// groups the group totals can differ from the Category1 total by up to
/// (groups sharing that rate − 1) yen for each tax rate of the transaction.
/// This drift is accepted (latent-audit L9): a header-level rounding cannot
/// be split across groups.
fn build_detail_query(request: &AggregationRequest, lang: &str) -> (String, Vec<BindValue>) {
    let (where_clause, where_binds) = build_where_clause(request.user_id, &request.filter);
    let order_field = request.order_by.to_order_by_field();
    let sort_order = request.sort_order.to_sql();
    let (group_key_expr, group_name_expr, joins, join_binds) =
        build_detail_group_pieces(&request.group_by, lang);

    let mut sql = format!(
        r#"
SELECT
    sub.group_key,
    sub.group_name,
    SUM(sub.signed_amount) AS total_amount,
    COUNT(DISTINCT sub.txn_id) AS count,
    -- Derive avg_amount from total / txn_count so `avg × count == total`
    -- always holds. `AVG(sub.signed_amount)` averages over `sub` rows, which
    -- are one per (txn × group × tax_rate × rounding_type) slice: a single
    -- transaction with 8 % and 10 % details produces two `sub` rows but only
    -- one distinct `txn_id`, so the raw AVG halves the reported average.
    -- The multiplication by 1.0 promotes the numerator to REAL before the
    -- division, preserving the truncate-toward-zero semantics of the prior
    -- `CAST(AVG(...) AS INTEGER)` shape.
    CAST(SUM(sub.signed_amount) * 1.0 / COUNT(DISTINCT sub.txn_id) AS INTEGER) AS avg_amount
FROM (
    SELECT
        agg.txn_id,
        agg.group_key,
        agg.group_name,
        CASE agg.cat1
            WHEN 'EXPENSE' THEN -1
            WHEN 'TRANSFER' THEN 0
            ELSE 1
        END
        * (
            agg.already_included_sum
            + CASE agg.rounding_type
                -- floor: integer division on positive integers truncates
                -- towards zero, which equals floor when the operands are
                -- positive (which they are: pretax_sum and (100 + rate)
                -- are both non-negative).
                WHEN 0 THEN agg.pretax_sum * (100 + agg.tax_rate) / 100
                -- half-away-from-zero: lift to REAL via 100.0 / 100.0 so
                -- ROUND() can see the fractional part.
                WHEN 1 THEN CAST(ROUND(agg.pretax_sum * (100.0 + agg.tax_rate) / 100.0) AS INTEGER)
                -- ceil for positive integers: (n + 99) / 100 with integer
                -- division. The historical `-CAST(-n / 100 AS INTEGER)`
                -- idiom looks plausible but is wrong here — SQLite's
                -- integer division truncates towards zero, which on the
                -- negated operand acts as ceil, so the double-negation
                -- collapses back to floor and shaves off the very 1-yen
                -- that ceil was supposed to add. Mirrors the Rust port.
                WHEN 2 THEN (agg.pretax_sum * (100 + agg.tax_rate) + 99) / 100
                ELSE agg.pretax_sum * (100 + agg.tax_rate) / 100
            END
        ) AS signed_amount
    FROM (
        SELECT
            th.TRANSACTION_ID AS txn_id,
            {gk} AS group_key,
            {gn} AS group_name,
            th.CATEGORY1_CODE AS cat1,
            COALESCE(td.TAX_RATE, 0) AS tax_rate,
            th.TAX_ROUNDING_TYPE AS rounding_type,
            -- AMOUNT is always tax-excluded (owner decision 2026-09-26).
            -- A tax-included header sums each row's own tax-included
            -- price; a row missing AMOUNT_INCLUDING_TAX (NULL, or the 0
            -- empty-input sentinel on a non-zero row) derives it from
            -- AMOUNT and TAX_RATE under the header rounding, mirroring
            -- `services::transaction::detail_included_amount`. The
            -- `{tax_included}` placeholder is `consts::TAX_INCLUDED`
            -- interpolated at build time.
            SUM(CASE
                -- A header without details (LEFT JOIN miss) counts with its
                -- own TOTAL_AMOUNT, as in the Category1 aggregation
                -- (latent-audit M10).
                WHEN td.DETAIL_ID IS NULL THEN th.TOTAL_AMOUNT
                WHEN th.TAX_INCLUDED_TYPE = {tax_included} THEN
                    CASE
                        WHEN td.AMOUNT_INCLUDING_TAX IS NULL
                          OR (td.AMOUNT_INCLUDING_TAX = 0 AND td.AMOUNT > 0)
                        THEN td.AMOUNT + CASE th.TAX_ROUNDING_TYPE
                            WHEN 1 THEN (td.AMOUNT * td.TAX_RATE + 50) / 100
                            WHEN 2 THEN (td.AMOUNT * td.TAX_RATE + 99) / 100
                            ELSE td.AMOUNT * td.TAX_RATE / 100
                        END
                        ELSE td.AMOUNT_INCLUDING_TAX
                    END
                ELSE 0
            END) AS already_included_sum,
            -- A tax-excluded header grosses up every row: per tax rate the
            -- AMOUNTs are summed here and rounded once in the middle query.
            -- No per-row "AMOUNT = AMOUNT_INCLUDING_TAX" short-circuit: a
            -- small row whose tax rounds to 0 would match it and skip the
            -- gross-up (latent-audit L1).
            SUM(CASE
                WHEN td.DETAIL_ID IS NULL THEN 0
                WHEN th.TAX_INCLUDED_TYPE != {tax_included} THEN td.AMOUNT
                ELSE 0
            END) AS pretax_sum
        FROM TRANSACTIONS_HEADER th
        LEFT JOIN TRANSACTIONS_DETAIL td
            ON th.USER_ID = td.USER_ID AND th.TRANSACTION_ID = td.TRANSACTION_ID
        {joins}
        WHERE {where_clause}
        GROUP BY th.TRANSACTION_ID, {gk}, {gn}, td.TAX_RATE, th.TAX_ROUNDING_TYPE, th.CATEGORY1_CODE
    ) agg
) sub
GROUP BY sub.group_key, sub.group_name
ORDER BY {order_field} {sort_order}
"#,
        gk = group_key_expr,
        gn = group_name_expr,
        joins = joins,
        where_clause = where_clause,
        order_field = order_field,
        sort_order = sort_order,
        tax_included = crate::consts::TAX_INCLUDED,
    );

    // Bind order matches the placeholder order inside the SQL string above:
    // inner subquery's join clauses (lang bind) come before its WHERE clause.
    let mut binds = join_binds;
    binds.extend(where_binds);

    if let Some(limit) = request.limit {
        sql.push_str("LIMIT ?");
        binds.push(BindValue::I64(limit as i64));
    }

    (sql, binds)
}

/// Resolve the per-grouping pieces that the detail-level subquery needs:
/// the SQL expression that produces the group key, the expression for the
/// human-readable name, and the JOIN clauses for the ancillary tables that
/// feed the name expression.
///
/// Only called from `build_detail_query`; panicking on non-detail variants is
/// a deliberate signal that the dispatcher in `build_query` is wrong, not a
/// runtime failure mode users could ever hit.
fn build_detail_group_pieces(
    group_by: &GroupBy,
    lang: &str,
) -> (String, String, String, Vec<BindValue>) {
    // A header without details (latent-audit M10) has no category2/3 or
    // product, so it gets its own group: NO_DETAILS_GROUP_KEY, prefixed with
    // the header's category1 for the category groupings (the dashboard picks
    // pie-chart slices by that prefix), named by the localised
    // `aggregation.no_details` resource.
    //
    // A detail may leave category2/3 empty (NULL). Those codes are COALESCEd
    // to '' so the key keeps its category1 prefix: `'EXPENSE/' || NULL` is
    // NULL, which merged every such detail, income and expense alike, into
    // one netted group the dashboard could not place (latent-scan2 A6).
    let no_details_join = "LEFT JOIN I18N_RESOURCES ndr ON ndr.RESOURCE_KEY = 'aggregation.no_details' \
                           AND ndr.LANG_CODE = ?";
    let no_details_name = "COALESCE(ndr.RESOURCE_VALUE, '')";
    let (key, name, joins, mut binds) = match group_by {
        GroupBy::Category2 => (
            format!(
                "CASE WHEN td.DETAIL_ID IS NULL THEN th.CATEGORY1_CODE || '/{nd}' \
                 ELSE td.CATEGORY1_CODE || '/' || COALESCE(td.CATEGORY2_CODE, '') END",
                nd = NO_DETAILS_GROUP_KEY
            ),
            "COALESCE(c2i.CATEGORY2_NAME_I18N, c2.CATEGORY2_NAME)".to_string(),
            "LEFT JOIN CATEGORY2 c2 ON td.USER_ID = c2.USER_ID \
             AND td.CATEGORY1_CODE = c2.CATEGORY1_CODE \
             AND td.CATEGORY2_CODE = c2.CATEGORY2_CODE\n\
             LEFT JOIN CATEGORY2_I18N c2i ON c2.USER_ID = c2i.USER_ID \
             AND c2.CATEGORY1_CODE = c2i.CATEGORY1_CODE \
             AND c2.CATEGORY2_CODE = c2i.CATEGORY2_CODE \
             AND c2i.LANG_CODE = ?"
                .to_string(),
            vec![BindValue::Str(lang.to_string())],
        ),
        GroupBy::Category3 => (
            format!(
                "CASE WHEN td.DETAIL_ID IS NULL THEN th.CATEGORY1_CODE || '/{nd}' \
                 ELSE td.CATEGORY1_CODE || '/' || COALESCE(td.CATEGORY2_CODE, '') \
                 || '/' || COALESCE(td.CATEGORY3_CODE, '') END",
                nd = NO_DETAILS_GROUP_KEY
            ),
            "COALESCE(c3i.CATEGORY3_NAME_I18N, c3.CATEGORY3_NAME)".to_string(),
            "LEFT JOIN CATEGORY3 c3 ON td.USER_ID = c3.USER_ID \
             AND td.CATEGORY1_CODE = c3.CATEGORY1_CODE \
             AND td.CATEGORY2_CODE = c3.CATEGORY2_CODE \
             AND td.CATEGORY3_CODE = c3.CATEGORY3_CODE\n\
             LEFT JOIN CATEGORY3_I18N c3i ON c3.USER_ID = c3i.USER_ID \
             AND c3.CATEGORY1_CODE = c3i.CATEGORY1_CODE \
             AND c3.CATEGORY2_CODE = c3i.CATEGORY2_CODE \
             AND c3.CATEGORY3_CODE = c3i.CATEGORY3_CODE \
             AND c3i.LANG_CODE = ?"
                .to_string(),
            vec![BindValue::Str(lang.to_string())],
        ),
        GroupBy::Product => (
            format!(
                "CASE WHEN td.DETAIL_ID IS NULL THEN '{nd}' \
                 ELSE CAST(COALESCE(td.PRODUCT_ID, 0) AS TEXT) END",
                nd = NO_DETAILS_GROUP_KEY
            ),
            // Fable-5 review #22 — empty string sentinel, swapped to
            // `i18n.t('common.unspecified')` on the frontend. See
            // the matching comment on the Shop branch above.
            "COALESCE(p.PRODUCT_NAME, '')".to_string(),
            "LEFT JOIN PRODUCTS p ON td.USER_ID = p.USER_ID AND td.PRODUCT_ID = p.PRODUCT_ID"
                .to_string(),
            Vec::new(),
        ),
        _ => unreachable!(
            "build_detail_group_pieces is only valid for Category2/Category3/Product"
        ),
    };
    binds.push(BindValue::Str(lang.to_string()));
    (
        key,
        // A missing category2/3 code (or product) finds no name row; return
        // '' explicitly rather than relying on sqlx decoding NULL TEXT as ""
        // (latent-scan2 A6, CodeRabbit on #169).
        format!(
            "CASE WHEN td.DETAIL_ID IS NULL THEN {no_details_name} ELSE COALESCE({name}, '') END"
        ),
        format!("{joins}\n{no_details_join}"),
        binds,
    )
}

/// Build account aggregation query using UNION ALL approach
///
/// Account aggregation requires special handling because:
/// - EXPENSE: uses FROM_ACCOUNT_CODE (money flows out)
/// - INCOME: uses TO_ACCOUNT_CODE (money flows in)
/// - TRANSFER: creates two records - FROM_ACCOUNT (outflow) and TO_ACCOUNT (inflow)
fn build_account_aggregation_query(request: &AggregationRequest) -> (String, Vec<BindValue>) {
    let user_id = request.user_id;
    let (date_sql, date_binds) = request.filter.date.to_sql_parts();
    let order_field = request.order_by.to_order_by_field();
    let sort_order = request.sort_order.to_sql();

    // Build additional filter conditions (amount, shop, scheduled,
    // category). Kept as (sql, binds) pairs so the four UNION ALL
    // branches below can each replay them in the same order without
    // re-running the builders.
    //
    // PR6 (Fable-5 #18): `request.filter.category` used to be silently
    // dropped here, so `group_by = "account"` combined with a category
    // constraint returned every transaction's account flow instead of
    // the filtered subset — a bloated total with no error to trace.
    // `Category1` bindings target `th.CATEGORY1_CODE` (present on
    // TRANSACTIONS_HEADER) and work cleanly. `Category2`/`Category3`
    // bind `td.CATEGORY*_CODE` (see CategoryFilter::to_sql_parts docs),
    // which is unresolved here because this query never joins
    // TRANSACTIONS_DETAIL — SQLite reports `no such column: td.*`
    // and the misuse surfaces fast instead of silently returning the
    // wrong rows.
    let mut additional_conditions: Vec<String> = Vec::new();
    let mut additional_binds: Vec<BindValue> = Vec::new();
    if !request.filter.include_scheduled {
        additional_conditions.push("th.IS_SCHEDULED = 0".to_string());
    }
    // Cancelled pairs drop out row by row, as in `build_where_clause`.
    additional_conditions.push(crate::sql_queries::AGGREGATION_EXCLUDE_CANCELLED.to_string());
    if let Some(ref amount) = request.filter.amount {
        if amount.has_condition() {
            let (sql, more) = amount.to_sql_parts();
            additional_conditions.push(sql);
            additional_binds.extend(more);
        }
    }
    if let Some(ref category) = request.filter.category {
        if category.has_condition() {
            let (sql, more) = category.to_sql_parts();
            additional_conditions.push(sql);
            additional_binds.extend(more);
        }
    }
    if let Some(shop_id) = request.filter.shop_id {
        additional_conditions.push("th.SHOP_ID = ?".to_string());
        additional_binds.push(BindValue::I64(shop_id));
    }
    let additional_where = if additional_conditions.is_empty() {
        String::new()
    } else {
        format!(" AND {}", additional_conditions.join(" AND "))
    };

    let mut sql = format!(
        r#"
SELECT
    account_data.account_code as group_key,
    -- Fable-5 review #22 — the NONE account is initialised via
    -- `initialize_none_account` with `template_name_ja` ("指定なし"),
    -- so `a.ACCOUNT_NAME` for it is Japanese regardless of the UI
    -- language. Return an empty string for both the NONE case and
    -- any unresolved account (defensive NULL) so the frontend's
    -- `aggregation-common.js::renderResults` can swap it for
    -- `i18n.t('common.unspecified')` uniformly across en/ja.
    CASE
        WHEN account_data.account_code = 'NONE' THEN ''
        ELSE COALESCE(a.ACCOUNT_NAME, '')
    END as group_name,
    SUM(account_data.amount) as total_amount,
    COUNT(*) as count,
    CAST(AVG(account_data.amount) AS INTEGER) as avg_amount
FROM (
    -- EXPENSE: FROM_ACCOUNT loses money (negative amount)
    SELECT th.FROM_ACCOUNT_CODE as account_code, -th.TOTAL_AMOUNT as amount
    FROM TRANSACTIONS_HEADER th
    WHERE th.USER_ID = ? AND th.CATEGORY1_CODE = 'EXPENSE' AND {date_sql}{additional_where}

    UNION ALL

    -- INCOME: TO_ACCOUNT gains money (positive amount)
    SELECT th.TO_ACCOUNT_CODE as account_code, th.TOTAL_AMOUNT as amount
    FROM TRANSACTIONS_HEADER th
    WHERE th.USER_ID = ? AND th.CATEGORY1_CODE = 'INCOME' AND {date_sql}{additional_where}

    UNION ALL

    -- TRANSFER FROM: FROM_ACCOUNT loses money (negative amount)
    SELECT th.FROM_ACCOUNT_CODE as account_code, -th.TOTAL_AMOUNT as amount
    FROM TRANSACTIONS_HEADER th
    WHERE th.USER_ID = ? AND th.CATEGORY1_CODE = 'TRANSFER' AND {date_sql}{additional_where}

    UNION ALL

    -- TRANSFER TO: TO_ACCOUNT gains money (positive amount)
    SELECT th.TO_ACCOUNT_CODE as account_code, th.TOTAL_AMOUNT as amount
    FROM TRANSACTIONS_HEADER th
    WHERE th.USER_ID = ? AND th.CATEGORY1_CODE = 'TRANSFER' AND {date_sql}{additional_where}
) AS account_data
LEFT JOIN ACCOUNTS a ON a.USER_ID = ? AND a.ACCOUNT_CODE = account_data.account_code
GROUP BY account_data.account_code
ORDER BY {order_field} {sort_order}
"#
    );

    // Bind order mirrors the placeholder order inside the SQL: four UNION
    // ALL branches (each: user_id → date_binds → additional_binds), then
    // the outer LEFT JOIN's `a.USER_ID = ?`.
    let mut binds: Vec<BindValue> = Vec::new();
    for _ in 0..4 {
        binds.push(BindValue::I64(user_id));
        binds.extend(date_binds.clone());
        binds.extend(additional_binds.clone());
    }
    binds.push(BindValue::I64(user_id));

    // Add LIMIT if specified
    if let Some(limit) = request.limit {
        sql.push_str("LIMIT ?");
        binds.push(BindValue::I64(limit as i64));
    }

    (sql, binds)
}

/// Build JOIN clauses based on grouping. Returns the SQL fragment and
/// the bind values that fragment expects (only the CATEGORY1_I18N join
/// binds a value — the `lang` code). Same reachability contract as
/// [`GroupBy::to_select_clause`]: called only from `build_header_query`
/// (Category1/Shop/Date). The four dead arms panic with `unreachable!()`
/// (PR10, Fable-5 #33) so a rerouting caller fails loudly instead of
/// producing a subtly-wrong join graph.
fn build_join_clauses(group_by: &GroupBy, _user_id: i64, lang: &str) -> (String, Vec<BindValue>) {
    match group_by {
        GroupBy::Category1 => (
            r#"
LEFT JOIN CATEGORY1 c1 ON th.USER_ID = c1.USER_ID AND th.CATEGORY1_CODE = c1.CATEGORY1_CODE
LEFT JOIN CATEGORY1_I18N c1i ON c1.USER_ID = c1i.USER_ID AND c1.CATEGORY1_CODE = c1i.CATEGORY1_CODE AND c1i.LANG_CODE = ?
"#
            .to_string(),
            vec![BindValue::Str(lang.to_string())],
        ),
        GroupBy::Shop => (
            r#"
LEFT JOIN SHOPS s ON th.USER_ID = s.USER_ID AND th.SHOP_ID = s.SHOP_ID
"#
            .to_string(),
            Vec::new(),
        ),
        GroupBy::Date => (String::new(), Vec::new()),
        GroupBy::Category2
        | GroupBy::Category3
        | GroupBy::Product
        | GroupBy::Account => unreachable!(
            "build_join_clauses is only called from build_header_query \
             (Category1/Shop/Date); {:?} must go through its dedicated \
             builder — build_detail_query for Category2/3/Product, \
             build_account_aggregation_query for Account.",
            group_by
        ),
    }
}

// =============================================================================
// Validation Errors
// =============================================================================

impl std::fmt::Display for AggregationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AggregationError::InvalidYear(year) => {
                write!(f, "Invalid year: {}. Year must be between 1900 and 2100.", year)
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

impl std::error::Error for AggregationError {}

// =============================================================================
// Wrapper Functions (Business Logic Layer)
// =============================================================================


/// Validate year value
fn validate_year(year: i32) -> Result<(), AggregationError> {
    if year < 1900 || year > 2100 {
        return Err(AggregationError::InvalidYear(year));
    }
    Ok(())
}

/// Validate start day (1-31)
fn validate_start_day(day: u32) -> Result<(), AggregationError> {
    if !(1..=31).contains(&day) {
        return Err(AggregationError::InvalidStartDay(day));
    }
    Ok(())
}

/// Validate start month (1-12)
fn validate_start_month(month: u32) -> Result<(), AggregationError> {
    if !(1..=12).contains(&month) {
        return Err(AggregationError::InvalidStartMonth(month));
    }
    Ok(())
}

/// Validate month value
fn validate_month(month: u32) -> Result<(), AggregationError> {
    if month < 1 || month > 12 {
        return Err(AggregationError::InvalidMonth(month));
    }
    Ok(())
}

/// Monthly aggregation request builder
///
/// Creates an aggregation request for a specific month with:
/// - Date validation (year/month validity, not future)
/// - Default sort by amount descending
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
///
/// # Example
/// ```ignore
/// use chrono::NaiveDate;
/// let request = monthly_aggregation(1, 2025, 11, GroupBy::Category1)?;
/// let sql = build_query(&request, "ja");
/// ```
pub fn monthly_aggregation(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    validate_year(year)?;
    validate_month(month)?;
    validate_start_day(start_day)?;

    let (start_date, end_date) =
        monthly_period_bounds(year, month, start_day).ok_or(AggregationError::InvalidYear(year))?;

    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Daily aggregation request builder
///
/// Creates an aggregation request for a specific day.
///
/// # Arguments
/// * `user_id` - User ID
/// * `date` - Target date
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
pub fn daily_aggregation(
    user_id: i64,
    date: NaiveDate,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    // Create filter for exact date
    let filter = AggregationFilter::new(DateFilter::Exact(date));
    
    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);
    
    Ok(request)
}

/// Period aggregation request builder
///
/// Creates an aggregation request for a custom date range.
/// Most flexible aggregation option - user specifies exact start and end dates.
///
/// # Arguments
/// * `user_id` - User ID
/// * `start_date` - Period start date (inclusive)
/// * `end_date` - Period end date (inclusive)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
///
/// # Example
/// ```ignore
/// use chrono::NaiveDate;
/// // Get aggregation for Oct 1 - Nov 20, 2025
/// let start = NaiveDate::from_ymd_opt(2025, 10, 1).unwrap();
/// let end = NaiveDate::from_ymd_opt(2025, 11, 20).unwrap();
/// let request = period_aggregation(1, start, end, GroupBy::Category1)?;
/// ```
pub fn period_aggregation(
    user_id: i64,
    start_date: NaiveDate,
    end_date: NaiveDate,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    // Validate date range
    if start_date > end_date {
        return Err(AggregationError::InvalidDateRange { 
            start: start_date, 
            end: end_date 
        });
    }

    // Create filter with date range
    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Weekly aggregation request builder
///
/// Creates an aggregation request for a specific week.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year
/// * `week` - Week number (1-53)
/// * `week_start` - Week start day (Sunday or Monday)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
pub fn weekly_aggregation(
    user_id: i64,
    year: i32,
    week: u32,
    week_start: WeekStart,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    validate_year(year)?;
    
    if week < 1 || week > 53 {
        return Err(AggregationError::InvalidMonth(week)); // Reuse error type
    }
    
    // Calculate week range
    let (start_date, end_date) = calculate_week_range(year, week, week_start)?;
    
    // Create filter for week range
    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Calculate the start and end date for a given week.
///
/// Week numbers follow ISO 8601, like the frontend's `getWeekNumber`
/// (aggregation-common.js): week 1 is the Monday-start week containing
/// January 4th, so it may begin in the previous December, and a year has 52
/// or 53 weeks. With `WeekStart::Sunday` the same-numbered week starts one
/// day earlier (the Sunday before the ISO Monday). The old computation
/// started week 1 at the first Monday / Sunday on or after January 1st,
/// which left the first days of the year in no week at all and disagreed
/// with the frontend's numbering (latent-audit L11). A week number the year
/// does not have (e.g. 53 in a 52-week year) is rejected.
fn calculate_week_range(
    year: i32,
    week: u32,
    week_start: WeekStart,
) -> Result<(NaiveDate, NaiveDate), AggregationError> {
    let iso_monday = NaiveDate::from_isoywd_opt(year, week, chrono::Weekday::Mon)
        .ok_or(AggregationError::InvalidMonth(week))?; // Reuse error type, as the 1..=53 check does

    let start_date = match week_start {
        WeekStart::Monday => iso_monday,
        WeekStart::Sunday => iso_monday
            .pred_opt()
            .ok_or(AggregationError::InvalidYear(year))?,
    };
    let end_date = start_date
        .checked_add_days(chrono::Days::new(6))
        .ok_or(AggregationError::InvalidYear(year))?;

    Ok((start_date, end_date))
}

/// Weekly aggregation by reference date
///
/// Creates an aggregation request for the week containing the reference date.
/// This is more user-friendly than week numbers.
///
/// # Arguments
/// * `user_id` - User ID
/// * `reference_date` - Any date within the target week
/// * `week_start` - Week start day (Sunday or Monday)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
///
/// # Example
/// ```ignore
/// use chrono::NaiveDate;
/// // Get aggregation for the week containing 2025-11-20, starting on Monday
/// let date = NaiveDate::from_ymd_opt(2025, 11, 20).unwrap();
/// let request = weekly_aggregation_by_date(1, date, WeekStart::Monday, GroupBy::Category1)?;
/// // This will aggregate Mon 2025-11-18 ~ Sun 2025-11-24
/// ```
pub fn weekly_aggregation_by_date(
    user_id: i64,
    reference_date: NaiveDate,
    week_start: WeekStart,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    use chrono::Weekday;
    
    // Calculate the start of the week containing reference_date
    let target_weekday = match week_start {
        WeekStart::Sunday => Weekday::Sun,
        WeekStart::Monday => Weekday::Mon,
    };
    
    let current_weekday = reference_date.weekday();
    let days_from_start = (7 + current_weekday.num_days_from_monday() as i32
        - target_weekday.num_days_from_monday() as i32) % 7;
    
    // checked_* (not `-` / `+`, which panic past chrono's date range): a
    // direct invoke can send a signed year such as "+262142-12-31"
    // (scan2-A5), as calculate_week_range already guards.
    let invalid_year = || AggregationError::InvalidYear(reference_date.year());
    let start_date = reference_date
        .checked_sub_days(chrono::Days::new(days_from_start as u64))
        .ok_or_else(invalid_year)?;
    let end_date = start_date
        .checked_add_days(chrono::Days::new(6))
        .ok_or_else(invalid_year)?;
    
    // Create filter for week range
    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));
    
    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);
    
    Ok(request)
}

/// Yearly aggregation request builder
///
/// Creates an aggregation request for a specific year.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year
/// * `year_start` - Year start month (January or April)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
pub fn yearly_aggregation(
    user_id: i64,
    year: i32,
    start_month: u32,
    start_day: u32,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    validate_year(year)?;
    validate_start_month(start_month)?;
    validate_start_day(start_day)?;

    let (start_date, end_date) = yearly_period_bounds(year, start_month, start_day)
        .ok_or(AggregationError::InvalidYear(year))?;

    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Monthly aggregation with category filter
///
/// Creates an aggregation request for a specific month filtered by category.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `category_filter` - Category filter
#[allow(dead_code)]
pub fn monthly_aggregation_by_category(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    category_filter: CategoryFilter,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.filter.category = Some(category_filter);
    Ok(request)
}

/// Monthly aggregation with amount filter
///
/// Creates an aggregation request for a specific month filtered by amount range.
/// Useful for finding high-expense items or small purchases.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `amount_filter` - Amount filter
#[allow(dead_code)]
pub fn monthly_aggregation_by_amount(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    amount_filter: AmountFilter,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.filter.amount = Some(amount_filter);
    Ok(request)
}

/// Monthly aggregation with custom sort
///
/// Creates an aggregation request for a specific month with custom sort order.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `order_by` - Sort field
/// * `sort_order` - Sort direction
#[allow(dead_code)]
pub fn monthly_aggregation_sorted(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    order_by: OrderField,
    sort_order: SortOrder,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.order_by = order_by;
    request.sort_order = sort_order;
    Ok(request)
}

/// Monthly aggregation with all options
///
/// Creates a fully customized aggregation request for a specific month.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `category_filter` - Optional category filter
/// * `amount_filter` - Optional amount filter
/// * `shop_id` - Optional shop ID filter
/// * `order_by` - Sort field
/// * `sort_order` - Sort direction
/// * `limit` - Optional result limit
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub fn monthly_aggregation_full(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    category_filter: Option<CategoryFilter>,
    amount_filter: Option<AmountFilter>,
    shop_id: Option<i64>,
    order_by: OrderField,
    sort_order: SortOrder,
    limit: Option<usize>,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.filter.category = category_filter;
    request.filter.amount = amount_filter;
    request.filter.shop_id = shop_id;
    request.order_by = order_by;
    request.sort_order = sort_order;
    request.limit = limit;
    Ok(request)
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

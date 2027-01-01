//! 繰り返し予定入出金（v2.1.0）の周期計算と DB アクセス。
//! 周期計算は純粋関数として切り出し、DB / Tauri コマンド層から独立してテスト可能にしている。

use chrono::{Datelike, Days, NaiveDate, Weekday};
use sqlx::SqlitePool;
use std::collections::HashSet;

use crate::api_error::ApiError;
use crate::services::holiday::{is_non_business_day, shift_for_holidays, HolidayShift};
use crate::services::period::end_of_month;
use crate::{sql_queries, consts, validation};
use crate::consts::RECURRING_RULE_ENTITY_LABEL;
pub use crate::types::recurring::{Cycle, MonthlyDayRule, CyclicSpec, CycleColumns, RecurringError, SaveRecurringRuleRequest, CreateRecurringRuleResult, RecurringRuleSummary};
#[cfg(test)]
pub use crate::types::recurring::SaveRecurringRuleDetailRequest;

mod dates;
pub use dates::{generate_dates, generate_dates_within_shift_window};
mod columns;
pub use columns::{cyclic_spec_to_columns, columns_to_cyclic_spec};

// ============================================================================
// RecurringService — DB アクセス層 (v2.1.0)
// ============================================================================

/// The first and last date a recurring rule may cover: the years whose
/// holidays are seeded at startup (consts::HOLIDAY_SEED_YEARS_*). Outside
/// them a holiday shift would silently find no holidays (latent-audit M15),
/// and the cap bounds how many occurrences one rule can generate
/// (latent-audit M18).
pub fn recurring_period_limits(today: NaiveDate) -> (NaiveDate, NaiveDate) {
    let first_year = today.year() - consts::HOLIDAY_SEED_YEARS_BACK;
    let last_year = today.year() + consts::HOLIDAY_SEED_YEARS_AHEAD;
    (
        NaiveDate::from_ymd_opt(first_year, 1, 1).unwrap_or(NaiveDate::MIN),
        NaiveDate::from_ymd_opt(last_year, 12, 31).unwrap_or(NaiveDate::MAX),
    )
}

impl std::fmt::Display for RecurringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecurringError::Database(e) => write!(f, "Database error: {}", e),
            RecurringError::Validation(message) => write!(f, "Validation error: {}", message),
            RecurringError::NotFound => write!(f, "Recurring rule not found"),
            RecurringError::TransferSameAccount => {
                write!(f, "Transfer source and destination accounts must differ")
            }
            RecurringError::AccountRequired => {
                write!(f, "An account is required for this category")
            }
            RecurringError::PeriodOutOfRange { first, last } => {
                write!(f, "The rule period must be between {} and {}", first, last)
            }
            RecurringError::HolidayShiftTooLong { date } => {
                write!(f, "Non-business days continue for more than 14 days around {}", date)
            }
        }
    }
}

impl std::error::Error for RecurringError {}

impl From<sqlx::Error> for RecurringError {
    fn from(err: sqlx::Error) -> Self {
        RecurringError::Database(err)
    }
}

/// Map the domain-specific `RecurringError` onto the wire-level `ApiError`
/// so the tauri command wrappers can `?`-propagate it into a structured
/// `{ code, message, entity? }` payload for the frontend classifier
/// (`res/js/recurring-rule.js` — direct `err.code` branching, no substring
/// matches). Matches the `From<CategoryError>` / `From<UserManagementError>`
/// shape (PR #100/#101).
///
/// Codes:
///   - `NotFound`        → `not_found` (entity="recurring rule")
///   - `Validation(message)` → `validation` (message preserved so the recurring
///                         screen can still dispatch bounded-field errors to
///                         the right inline input)
///   - `Database(e)`     → `database`
impl From<RecurringError> for ApiError {
    fn from(err: RecurringError) -> Self {
        match err {
            RecurringError::NotFound => ApiError::not_found(RECURRING_RULE_ENTITY_LABEL),
            RecurringError::Validation(message) => ApiError::validation(message),
            RecurringError::TransferSameAccount => ApiError::transfer_same_account(),
            RecurringError::AccountRequired => ApiError::account_required(),
            RecurringError::PeriodOutOfRange { first, last } => {
                ApiError::recurring_period_out_of_range(
                    &first.format("%Y-%m-%d").to_string(),
                    &last.format("%Y-%m-%d").to_string(),
                )
            }
            RecurringError::HolidayShiftTooLong { date } => {
                ApiError::recurring_holiday_shift_too_long(&date.format("%Y-%m-%d").to_string())
            }
            RecurringError::Database(e) => ApiError::database(e.to_string()),
        }
    }
}

pub struct RecurringService {
    pool: SqlitePool,
}

impl RecurringService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// The first and last date a recurring rule may cover right now:
    /// `recurring_period_limits` for today, clamped to the years actually
    /// seeded in HOLIDAYS_STANDARD (holidays are seeded at startup, so an app
    /// left running across New Year has one seeded year less ahead). The
    /// last date stops one year before the last seeded year: a "next
    /// business day" shift from Dec 31 walks into January, whose holidays
    /// must be seeded too (scan2-R7; the startup seeding covers one year
    /// more than `recurring_period_limits`, so this costs nothing normally).
    /// The recurring screen asks for these so its date pickers, pre-check and
    /// error message use the same bounds (latent-audit M15 / M18).
    pub async fn period_limits(&self) -> Result<(NaiveDate, NaiveDate), RecurringError> {
        let (mut first, mut last) = recurring_period_limits(chrono::Local::now().date_naive());
        let (seeded_first, seeded_last): (Option<String>, Option<String>) =
            sqlx::query_as(sql_queries::HOLIDAYS_STANDARD_JP_DATE_RANGE)
                .fetch_one(&self.pool)
                .await?;
        let year_of = |d: &str| d.get(..4).and_then(|y| y.parse::<i32>().ok());
        if let Some(y) = seeded_first.as_deref().and_then(year_of) {
            first = first.max(NaiveDate::from_ymd_opt(y, 1, 1).unwrap_or(first));
        }
        if let Some(y) = seeded_last.as_deref().and_then(year_of) {
            last = last.min(NaiveDate::from_ymd_opt(y - 1, 12, 31).unwrap_or(last));
        }
        Ok((first, last))
    }

    /// Save a recurring rule and generate the matching IS_SCHEDULED=1 occurrences
    /// in a single transaction. Each generated TRANSACTIONS_HEADER row carries
    /// the new RULE_ID — that is the only marker tying occurrences back to the
    /// rule, so confirming or deleting individual rows leaves the rest untouched.
    /// Returns the new RULE_ID, the number of occurrences generated, and the
    /// first generated TRANSACTION_ID (if any) for callers that want to surface
    /// it in a result message.
    pub async fn create_rule_with_instances(
        &self,
        user_id: i64,
        request: SaveRecurringRuleRequest,
    ) -> Result<CreateRecurringRuleResult, RecurringError> {
        let (start, end, total_amount) = validate_rule_request(&request)?;
        self.validate_rule_references(user_id, &request).await?;
        validate_rule_text_lengths(&request)?;

        // Latent-audit M15 / M18 — the period must stay within the years with
        // seeded holiday data. Checked after the input-only validation above,
        // since it reads the holiday table.
        let (first, last) = self.period_limits().await?;
        if start < first || end > last {
            return Err(RecurringError::PeriodOutOfRange { first, last });
        }

        let columns = build_cycle_columns(&request, start, end)?;
        let spec = columns_to_cyclic_spec(&columns).map_err(RecurringError::Validation)?;

        // ----- Fetch holidays (only when shift may apply) -----
        let holidays = if matches!(spec.holiday_shift, HolidayShift::None) {
            HashSet::new()
        } else {
            self.fetch_holidays_for(user_id, start, end).await?
        };

        let dates = generate_dates_within_shift_window(&spec, start, end, &holidays)
            .map_err(|date| RecurringError::HolidayShiftTooLong { date })?;

        // ----- Persist rule + instances atomically -----
        let mut tx = self.pool.begin().await?;
        let (rule_id, memo_ids) =
            insert_rule_with_detail(&mut tx, user_id, &request, &columns, (start, end), total_amount).await?;
        let first_id =
            insert_occurrences(&mut tx, user_id, &request, &dates, total_amount, rule_id, memo_ids).await?;

        tx.commit().await?;

        Ok(CreateRecurringRuleResult {
            rule_id,
            generated_count: dates.len(),
            first_transaction_id: first_id,
        })
    }

    /// The shop / product a rule names must belong to `user_id`.
    async fn validate_rule_references(
        &self,
        user_id: i64,
        request: &SaveRecurringRuleRequest,
    ) -> Result<(), RecurringError> {
        // The shop / product must belong to this user (latent-audit L2).
        use crate::services::transaction::owned_by_user;
        if !owned_by_user(&self.pool, sql_queries::SHOP_EXISTS_FOR_USER, user_id, request.shop_id).await? {
            return Err(RecurringError::Validation("Shop not found".to_string()));
        }
        if !owned_by_user(
            &self.pool,
            sql_queries::PRODUCT_EXISTS_FOR_USER,
            user_id,
            request.detail.product_id,
        )
        .await?
        {
            return Err(RecurringError::Validation("Product not found".to_string()));
        }

        Ok(())
    }

    /// List all active recurring rules for a user, with each rule's currently
    /// materialized occurrence count. Used by the rule list UI to show what
    /// the user has registered and how many TRANSACTIONS_HEADER rows each
    /// rule currently owns.
    pub async fn list_rules(
        &self,
        user_id: i64,
    ) -> Result<Vec<RecurringRuleSummary>, RecurringError> {
        use sqlx::Row;

        let rows = sqlx::query(sql_queries::RECURRING_RULES_LIST_BY_USER)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let summaries = rows
            .into_iter()
            .map(|row| RecurringRuleSummary {
                rule_id: row.get::<i64, _>("RULE_ID"),
                rule_name: row.get::<Option<String>, _>("RULE_NAME"),
                period_unit: row.get::<String, _>("PERIOD_UNIT"),
                period_interval: row.get::<i64, _>("PERIOD_INTERVAL"),
                start_date: row.get::<String, _>("START_DATE"),
                end_date: row.get::<String, _>("END_DATE"),
                total_amount: row.get::<i64, _>("TOTAL_AMOUNT"),
                holiday_shift_type: row.get::<i32, _>("HOLIDAY_SHIFT_TYPE"),
                occurrence_count: row.get::<i64, _>("OCCURRENCE_COUNT"),
            })
            .collect();

        Ok(summaries)
    }

    /// Delete a recurring rule. The user picks one of two semantics in the UI:
    ///
    /// - `cascade = true`  → also drop the rule's still-scheduled
    ///   TRANSACTIONS_HEADERs (and their DETAILs via the existing FK).
    ///   Occurrences already confirmed (`IS_SCHEDULED = 0`) are real
    ///   transactions: they are kept and detached, never deleted
    ///   (latent-audit H2).
    /// - `cascade = false` → keep the generated occurrences as standalone
    ///   scheduled transactions; only their `RULE_ID` is cleared so they no
    ///   longer reference the now-deleted rule.
    ///
    /// Either way the rule itself and its `RECURRING_RULE_DETAILS` row go away
    /// (the latter via `ON DELETE CASCADE`). All steps run inside one
    /// transaction so a partial failure leaves nothing dangling.
    pub async fn delete_rule(
        &self,
        user_id: i64,
        rule_id: i64,
        cascade: bool,
    ) -> Result<(), RecurringError> {
        let mut tx = self.pool.begin().await?;

        if cascade {
            sqlx::query(sql_queries::TRANSACTIONS_HEADER_DELETE_BY_RULE)
                .bind(rule_id)
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
        }
        // Detach whatever is left: every occurrence in detach mode, and the
        // confirmed ones the cascade path deliberately kept.
        sqlx::query(sql_queries::TRANSACTIONS_HEADER_DETACH_FROM_RULE)
            .bind(rule_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

        // The rule delete itself must hit exactly one row. Zero means the
        // rule was already removed (concurrent op from another window, or
        // a stale/foreign rule_id) — return NotFound instead of committing
        // an empty transaction and showing a fake success toast. The prior
        // cascade/detach step tolerates zero rows because a fresh rule can
        // legitimately have no materialized occurrences.
        let result = sqlx::query(sql_queries::RECURRING_RULES_DELETE)
            .bind(rule_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(RecurringError::NotFound);
        }

        tx.commit().await?;
        Ok(())
    }

    /// Fetch holidays applicable to this user within a window slightly wider than
    /// [start, end] — HolidayShift::Prev/Next can land outside the rule's period
    /// (e.g. Jan 1 holiday shifted back to Dec 31 of the previous year), so we
    /// pad ±14 days to cover any plausible chain of consecutive non-business days.
    async fn fetch_holidays_for(
        &self,
        user_id: i64,
        start: NaiveDate,
        end: NaiveDate,
    ) -> Result<HashSet<NaiveDate>, RecurringError> {
        Ok(crate::services::holiday::fetch_holidays(&self.pool, user_id, start, end).await?)
    }
}

/// Check the values of a rule request that need no database, in the order
/// the errors are reported. Returns the parsed period and the total amount
/// derived from the single detail.
fn validate_rule_request(
    request: &SaveRecurringRuleRequest,
) -> Result<(NaiveDate, NaiveDate, i64), RecurringError> {
    // ----- Parse + validate inputs -----
    let start = NaiveDate::parse_from_str(&request.start_date, "%Y-%m-%d")
        .map_err(|_| RecurringError::Validation(
            format!("Invalid start_date: {}", request.start_date)
        ))?;
    let end = NaiveDate::parse_from_str(&request.end_date, "%Y-%m-%d")
        .map_err(|_| RecurringError::Validation(
            format!("Invalid end_date: {}", request.end_date)
        ))?;
    if start > end {
        return Err(RecurringError::Validation(
            "start_date must be on or before end_date".to_string(),
        ));
    }
    // Latent-audit L13 — shifting a daily occurrence off a holiday lands
    // it on a day that already has one (or past the end date), so a
    // daily rule has no holiday shift.
    if request.period_unit == consts::PERIOD_UNIT_DAY
        && request.holiday_shift_type != consts::HOLIDAY_SHIFT_NONE
    {
        return Err(RecurringError::Validation(
            "Holiday shift is not available for a daily rule".to_string(),
        ));
    }
    if request.detail.item_name.trim().is_empty() {
        return Err(RecurringError::Validation(
            "DETAIL.item_name must not be empty".to_string(),
        ));
    }

    // Latent-audit M16 — apply the same write validation as a normal
    // transaction (TransactionService::save_transaction_header /
    // add_transaction_detail); without it every generated occurrence
    // could carry a value the regular edit path later rejects.
    if crate::services::transaction::missing_required_account(
        &request.category1_code,
        &request.from_account_code,
        &request.to_account_code,
    ) {
        return Err(RecurringError::AccountRequired);
    }
    if request.category1_code == "TRANSFER"
        && request.from_account_code == request.to_account_code
    {
        return Err(RecurringError::TransferSameAccount);
    }
    // scan2-R6 — the detail carries its header's category1, as
    // TransactionService::ensure_detail_category1_matches requires for a
    // normal transaction (latent-audit M2); a mismatch would put every
    // occurrence in the wrong aggregation group.
    if request.detail.category1_code != request.category1_code {
        return Err(RecurringError::Validation(
            "Detail category must match the transaction's category".to_string(),
        ));
    }
    if ![consts::TAX_ROUND_DOWN, consts::TAX_ROUND_HALF_UP, consts::TAX_ROUND_UP]
        .contains(&request.tax_rounding_type)
    {
        return Err(RecurringError::Validation(
            "Invalid tax rounding type".to_string(),
        ));
    }
    if ![consts::TAX_INCLUDED, consts::TAX_EXCLUDED].contains(&request.tax_included_type) {
        return Err(RecurringError::Validation(
            "Invalid tax included type".to_string(),
        ));
    }
    if request.detail.amount < 0 || request.detail.amount > consts::MAX_AMOUNT {
        return Err(RecurringError::Validation(
            "DETAIL.amount must be between 0 and 999,999,999".to_string(),
        ));
    }
    if request.detail.tax_rate < 0 || request.detail.tax_rate > 100 {
        return Err(RecurringError::Validation(
            "DETAIL.tax_rate must be between 0 and 100".to_string(),
        ));
    }
    if request.detail.tax_amount < 0 {
        return Err(RecurringError::Validation(
            "DETAIL.tax_amount cannot be negative".to_string(),
        ));
    }
    // Latent-audit M17 — the rule has exactly one detail, so its total
    // is derived from it the same way a transaction header's
    // recommended total is; the request's `total_amount` is ignored.
    // A typed total defaulted to 0 and was never checked against the
    // detail, which generated 0-yen occurrences.
    let total_amount = crate::services::transaction::calculate_recommended_total_with_settings(
        &[crate::services::transaction::DetailForRecalculation {
            amount: request.detail.amount,
            amount_including_tax: request.detail.amount_including_tax,
            tax_rate: i64::from(request.detail.tax_rate),
        }],
        request.tax_rounding_type,
        request.tax_included_type,
    );
    if !(0..=consts::MAX_AMOUNT).contains(&total_amount) {
        return Err(RecurringError::Validation(
            "TOTAL_AMOUNT must be between 0 and 999,999,999".to_string(),
        ));
    }
    Ok((start, end, total_amount))
}

/// Bounded-field length checks of a rule request.
fn validate_rule_text_lengths(request: &SaveRecurringRuleRequest) -> Result<(), RecurringError> {
    // Bounded-field length checks (Issue #37 Phase 2-3, character count).
    validation::validate_optional_max_chars(
        "Rule name",
        request.rule_name.as_ref(),
        consts::MAX_RULE_NAME_LEN,
    )
    .map_err(RecurringError::Validation)?;
    validation::validate_max_chars(
        "Item name",
        &request.detail.item_name,
        consts::MAX_ITEM_NAME_LEN,
    )
    .map_err(RecurringError::Validation)?;
    validation::validate_memo("Header memo", request.header_memo.as_ref())
        .map_err(RecurringError::Validation)?;
    validation::validate_memo("Detail memo", request.detail.detail_memo.as_ref())
        .map_err(RecurringError::Validation)?;

    Ok(())
}

/// The rule's cycle as stored in RECURRING_RULES, with a daily rule's
/// anchor filled in.
fn build_cycle_columns(
    request: &SaveRecurringRuleRequest,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<CycleColumns, RecurringError> {
    // A daily rule's anchor defaults to the start date when blank, and
    // must not lie after the end date: the series only walks forward
    // from the anchor, so a late anchor silently created a rule with
    // missing or zero occurrences (latent-scan2 R2).
    let is_daily = request.period_unit == consts::PERIOD_UNIT_DAY;
    let anchor_date = match request.anchor_date.as_deref().map(str::trim) {
        Some("") | None if is_daily => Some(start),
        Some("") | None => None,
        Some(s) => Some(NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| {
            RecurringError::Validation(format!("Invalid anchor_date: {}", s))
        })?),
    };
    if is_daily && anchor_date.is_some_and(|a| a > end) {
        return Err(RecurringError::Validation(
            "anchor_date must be on or before end_date".to_string(),
        ));
    }
    let columns = CycleColumns {
        period_unit: request.period_unit.clone(),
        period_interval: request.period_interval,
        anchor_date,
        day_of_week: request.day_of_week,
        month_day_rule_type: request.month_day_rule_type.clone(),
        day_of_month: request.day_of_month,
        week_of_month: request.week_of_month,
        month_of_year: request.month_of_year,
        holiday_shift_type: request.holiday_shift_type,
    };
    Ok(columns)
}

/// Insert the memos, the rule and its detail. Returns the new RULE_ID and
/// the (header, detail) MEMO_IDs the occurrences share.
async fn insert_rule_with_detail(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
    request: &SaveRecurringRuleRequest,
    columns: &CycleColumns,
    (start, end): (NaiveDate, NaiveDate),
    total_amount: i64,
) -> Result<(i64, (Option<i64>, Option<i64>)), RecurringError> {
    let header_memo_id = match &request.header_memo {
        Some(text) if !text.trim().is_empty() => {
            let r = sqlx::query(sql_queries::MEMO_INSERT)
                .bind(user_id)
                .bind(text)
                .execute(&mut **tx)
                .await?;
            Some(r.last_insert_rowid())
        }
        _ => None,
    };

    let detail_memo_id = match &request.detail.detail_memo {
        Some(text) if !text.trim().is_empty() => {
            let r = sqlx::query(sql_queries::MEMO_INSERT)
                .bind(user_id)
                .bind(text)
                .execute(&mut **tx)
                .await?;
            Some(r.last_insert_rowid())
        }
        _ => None,
    };

    let rule_result = sqlx::query(sql_queries::RECURRING_RULES_INSERT)
        .bind(user_id)
        .bind(&request.rule_name)
        .bind(&columns.period_unit)
        .bind(columns.period_interval as i64)
        .bind(columns.anchor_date.map(|d| d.format("%Y-%m-%d").to_string()))
        .bind(columns.day_of_week.map(|v| v as i64))
        .bind(&columns.month_day_rule_type)
        .bind(columns.day_of_month.map(|v| v as i64))
        .bind(columns.week_of_month.map(|v| v as i64))
        .bind(columns.month_of_year.map(|v| v as i64))
        .bind(columns.holiday_shift_type)
        .bind(start.format("%Y-%m-%d").to_string())
        .bind(end.format("%Y-%m-%d").to_string())
        .bind(request.shop_id)
        .bind(&request.category1_code)
        .bind(&request.from_account_code)
        .bind(&request.to_account_code)
        .bind(total_amount)
        .bind(request.tax_rounding_type)
        .bind(request.tax_included_type)
        .bind(header_memo_id)
        .execute(&mut **tx)
        .await?;
    let rule_id = rule_result.last_insert_rowid();

    sqlx::query(sql_queries::RECURRING_RULE_DETAILS_INSERT)
        .bind(rule_id)
        .bind(user_id)
        .bind(&request.detail.category1_code)
        .bind(&request.detail.category2_code)
        .bind(&request.detail.category3_code)
        .bind(&request.detail.item_name)
        .bind(request.detail.amount)
        .bind(request.detail.tax_amount)
        .bind(request.detail.tax_rate)
        .bind(request.detail.amount_including_tax)
        .bind(detail_memo_id)
        .execute(&mut **tx)
        .await?;

    Ok((rule_id, (header_memo_id, detail_memo_id)))
}

/// Insert one scheduled transaction (header + detail) per date. Returns the
/// first TRANSACTION_ID, if any.
async fn insert_occurrences(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
    request: &SaveRecurringRuleRequest,
    dates: &[NaiveDate],
    total_amount: i64,
    rule_id: i64,
    (header_memo_id, detail_memo_id): (Option<i64>, Option<i64>),
) -> Result<Option<i64>, RecurringError> {
    let mut first_id: Option<i64> = None;

    for date in dates {
        let datetime_str = format!("{} 00:00:00", date.format("%Y-%m-%d"));
        let header_result =
            sqlx::query(sql_queries::TRANSACTIONS_HEADER_INSERT_FOR_RECURRING)
                .bind(user_id)
                .bind(request.shop_id)
                .bind(&datetime_str)
                .bind(&request.category1_code)
                .bind(&request.from_account_code)
                .bind(&request.to_account_code)
                .bind(total_amount)
                .bind(request.tax_rounding_type)
                .bind(request.tax_included_type)
                .bind(header_memo_id)
                .bind(rule_id)
                .execute(&mut **tx)
                .await?;
        let header_id = header_result.last_insert_rowid();
        if first_id.is_none() {
            first_id = Some(header_id);
        }

        sqlx::query(sql_queries::TRANSACTION_DETAIL_INSERT_FULL)
            .bind(header_id)
            .bind(user_id)
            .bind(&request.detail.category1_code)
            .bind(&request.detail.category2_code)
            .bind(&request.detail.category3_code)
            .bind(&request.detail.item_name)
            .bind(request.detail.amount)
            .bind(request.detail.tax_amount)
            .bind(request.detail.tax_rate)
            .bind(request.detail.amount_including_tax)
            .bind(request.detail.product_id)
            .bind(detail_memo_id)
            .execute(&mut **tx)
            .await?;
    }

    Ok(first_id)
}

#[cfg(test)]
#[path = "unit_tests/recurring.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/recurring.rs"]
mod latent_audit;

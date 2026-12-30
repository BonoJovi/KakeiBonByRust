use sqlx::{SqlitePool, Row};
use serde::{Serialize, Deserialize};
use crate::api_error::ApiError;
use crate::{sql_queries, consts, validation};
use crate::services::like_escape::escape_like_pattern;

const ENTITY_LABEL: &str = "Transaction";

/// Upper bound for page size in paginated transaction listings
const MAX_PER_PAGE: i64 = 500;

/// Transaction header data structure
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TransactionHeader {
    #[sqlx(rename = "TRANSACTION_ID")]
    pub transaction_id: i64,
    #[sqlx(rename = "USER_ID")]
    pub user_id: i64,
    #[sqlx(rename = "SHOP_ID")]
    pub shop_id: Option<i64>,
    #[sqlx(rename = "TRANSACTION_DATE")]
    pub transaction_date: String,
    #[sqlx(rename = "CATEGORY1_CODE")]
    pub category1_code: String,
    #[sqlx(rename = "FROM_ACCOUNT_CODE")]
    pub from_account_code: String,
    #[sqlx(rename = "TO_ACCOUNT_CODE")]
    pub to_account_code: String,
    #[sqlx(rename = "TOTAL_AMOUNT")]
    pub total_amount: i64,
    #[sqlx(rename = "TAX_ROUNDING_TYPE")]
    pub tax_rounding_type: i64,
    #[sqlx(rename = "TAX_INCLUDED_TYPE")]
    pub tax_included_type: i64,
    #[sqlx(rename = "MEMO_ID")]
    pub memo_id: Option<i64>,
    #[sqlx(rename = "IS_DISABLED")]
    pub is_disabled: i64,
    #[sqlx(rename = "IS_SCHEDULED")]
    pub is_scheduled: i64,
    #[sqlx(rename = "ENTRY_DT")]
    pub entry_dt: String,
    #[sqlx(rename = "UPDATE_DT")]
    pub update_dt: Option<String>,
}

/// Request structure for saving transaction header
#[derive(Debug, Deserialize, Clone)]
pub struct SaveTransactionRequest {
    pub shop_id: Option<i64>,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub transaction_date: String,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub memo: Option<String>,
    pub is_scheduled: Option<i64>,
}

/// Transaction detail data structure
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TransactionDetail {
    #[sqlx(rename = "DETAIL_ID")]
    pub detail_id: i64,
    #[sqlx(rename = "TRANSACTION_ID")]
    pub transaction_id: i64,
    #[sqlx(rename = "USER_ID")]
    pub user_id: i64,
    #[sqlx(rename = "CATEGORY1_CODE")]
    pub category1_code: String,
    #[sqlx(rename = "CATEGORY2_CODE")]
    pub category2_code: Option<String>,
    #[sqlx(rename = "CATEGORY3_CODE")]
    pub category3_code: Option<String>,
    #[sqlx(rename = "ITEM_NAME")]
    pub item_name: String,
    #[sqlx(rename = "AMOUNT")]
    pub amount: i64,
    #[sqlx(rename = "TAX_AMOUNT")]
    pub tax_amount: i64,
    #[sqlx(rename = "TAX_RATE")]
    pub tax_rate: i32,
    #[sqlx(rename = "AMOUNT_INCLUDING_TAX")]
    pub amount_including_tax: Option<i64>,
    #[sqlx(rename = "PRODUCT_ID")]
    pub product_id: Option<i64>,
    #[sqlx(rename = "MEMO_ID")]
    pub memo_id: Option<i64>,
    #[sqlx(rename = "ENTRY_DT")]
    pub entry_dt: String,
    #[sqlx(rename = "UPDATE_DT")]
    pub update_dt: Option<String>,
}

/// Request structure for saving transaction detail
#[derive(Debug, Deserialize, Clone)]
pub struct SaveTransactionDetailRequest {
    pub detail_id: Option<i64>,
    pub category1_code: String,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
    pub item_name: String,
    pub amount: i64,
    pub tax_rate: i32,
    pub tax_amount: i64,
    pub amount_including_tax: Option<i64>,
    #[serde(default)]
    pub product_id: Option<i64>,
    pub memo: Option<String>,
}

/// Transaction detail with related information for display
#[derive(Debug, Serialize, Deserialize)]
pub struct TransactionDetailWithInfo {
    pub detail_id: i64,
    pub transaction_id: i64,
    pub user_id: i64,
    pub category1_code: String,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
    pub category1_name: Option<String>,
    pub category2_name: Option<String>,
    pub category3_name: Option<String>,
    pub item_name: String,
    pub amount: i64,
    pub tax_amount: i64,
    pub tax_rate: i32,
    pub amount_including_tax: Option<i64>,
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
    pub manufacturer_name: Option<String>,
    pub memo_id: Option<i64>,
    pub memo_text: Option<String>,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}

/// Transaction header with related information for display
#[derive(Debug, Serialize, Deserialize)]
pub struct TransactionHeaderWithInfo {
    pub transaction_id: i64,
    pub user_id: i64,
    pub shop_id: Option<i64>,
    pub shop_name: Option<String>,
    pub transaction_date: String,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub from_account_name: Option<String>,
    pub to_account_name: Option<String>,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub memo_id: Option<i64>,
    pub memo_text: Option<String>,
    pub is_disabled: i64,
    pub is_scheduled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
    /// `"expense"` (this expense was cancelled) or `"refund"` (this income is
    /// the refund of a cancelled expense); `None` outside a cancelled pair.
    pub cancel_role: Option<String>,
    /// The date of the other transaction of the pair, when in one.
    pub cancel_partner_date: Option<String>,
}

/// Transaction data structure for list display (header-based)
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Transaction {
    #[sqlx(rename = "TRANSACTION_ID")]
    pub transaction_id: i64,
    #[sqlx(rename = "USER_ID")]
    pub user_id: i64,
    #[sqlx(rename = "TRANSACTION_DATE")]
    pub transaction_date: String,  // YYYY-MM-DD HH:MM:SS format (datetime)
    #[sqlx(rename = "CATEGORY1_CODE")]
    pub category1_code: String,
    #[sqlx(rename = "FROM_ACCOUNT_CODE")]
    pub from_account_code: String,
    #[sqlx(rename = "TO_ACCOUNT_CODE")]
    pub to_account_code: String,
    #[sqlx(rename = "TOTAL_AMOUNT")]
    pub total_amount: i64,
    #[sqlx(rename = "TAX_ROUNDING_TYPE")]
    pub tax_rounding_type: i64,
    #[sqlx(rename = "MEMO_ID")]
    pub memo_id: Option<i64>,
    #[sqlx(rename = "IS_SCHEDULED")]
    pub is_scheduled: i64,
    #[sqlx(rename = "CATEGORY1_NAME")]
    pub category1_name: Option<String>,
    #[sqlx(rename = "FROM_ACCOUNT_NAME")]
    pub from_account_name: Option<String>,
    #[sqlx(rename = "TO_ACCOUNT_NAME")]
    pub to_account_name: Option<String>,
    #[sqlx(rename = "MEMO_TEXT")]
    pub memo_text: Option<String>,
    /// `"expense"` / `"refund"` in a cancelled pair, `None` otherwise.
    #[sqlx(rename = "CANCEL_ROLE")]
    pub cancel_role: Option<String>,
    /// Item name of the first detail (lowest DETAIL_ID), shown as the
    /// list's description; None when the transaction has no details.
    #[sqlx(rename = "FIRST_ITEM_NAME")]
    pub first_item_name: Option<String>,
    #[sqlx(rename = "DETAIL_COUNT")]
    pub detail_count: i64,
}

/// Transaction list response with pagination
#[derive(Debug, Serialize)]
pub struct TransactionListResponse {
    pub transactions: Vec<Transaction>,
    pub total_count: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

/// Transaction service for managing income/expense data
pub struct TransactionService {
    pool: SqlitePool,
}

#[derive(Debug)]
pub enum TransactionError {
    DatabaseError(String),
    ValidationError(String),
    NotFound,
    /// Fable-5 review #20 (CodeRabbit on #127) — TRANSFER was submitted
    /// with `from_account_code == to_account_code`. Kept as its own
    /// variant (rather than a generic `ValidationError`) so the
    /// `From<TransactionError> for ApiError` bridge can map it to a
    /// dedicated `transfer_same_account` code the frontend renders
    /// with an i18n key, instead of leaking the raw English message
    /// through `formatApiError` on a ja-JP UI.
    TransferSameAccount,
    /// Latent-audit M2 — the update changes the header's category1 while
    /// the transaction has details. Their category2/3 belong to the old
    /// category1, so the change is refused (mapped to the
    /// `category1_has_details` code) instead of leaving header and details
    /// disagreeing on income / expense.
    Category1HasDetails,
    /// The account the category needs is the NONE account; see
    /// `missing_required_account`. Mapped to the `account_required` code.
    AccountRequired,
    /// Cancel refused: not an actual (non-scheduled) expense, or already in
    /// a cancelled pair (as the expense or as a refund).
    CancellationNotAllowed,
    /// Cancel refused: the refund date is before the expense date.
    CancellationDateBeforeExpense,
    /// Edit refused: it would change the amount, category1, accounts or
    /// scheduled flag of a transaction in a cancelled pair, or put the
    /// refund before the expense.
    CancellationLocked,
}

impl std::fmt::Display for TransactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            TransactionError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            TransactionError::NotFound => write!(f, "Transaction not found"),
            TransactionError::TransferSameAccount => {
                write!(f, "Transfer source and destination accounts must be different")
            }
            TransactionError::Category1HasDetails => {
                write!(f, "Category cannot be changed while the transaction has details")
            }
            TransactionError::AccountRequired => {
                write!(f, "An account is required for this category")
            }
            TransactionError::CancellationNotAllowed => {
                write!(f, "Only an actual expense that is not cancelled yet can be cancelled")
            }
            TransactionError::CancellationDateBeforeExpense => {
                write!(f, "The refund date cannot be before the expense date")
            }
            TransactionError::CancellationLocked => {
                write!(f, "A cancelled transaction or its refund cannot be changed this way")
            }
        }
    }
}

impl std::error::Error for TransactionError {}

impl From<sqlx::Error> for TransactionError {
    fn from(err: sqlx::Error) -> Self {
        TransactionError::DatabaseError(err.to_string())
    }
}

/// Map the domain-specific `TransactionError` onto the wire-level `ApiError`
/// so the tauri command wrappers can `?`-propagate it into a structured
/// `{ code, message, entity? }` payload for the frontend classifier
/// (`res/js/transaction-management.js` / `transaction-detail-management.js`
/// — direct `err.code` branching, no substring matches). Matches the
/// `From<RecurringError>` shape (PR2a) and the earlier
/// `From<CategoryError>` / `From<UserManagementError>` rollouts
/// (PR #100/#101).
///
/// Codes:
///   - `NotFound`              → `not_found` (entity="transaction")
///   - `ValidationError(msg)`  → `validation` (message preserved so the
///                               screens can still dispatch bounded-field
///                               errors — `"Item name must be …"`,
///                               `"Memo must be …"` — to the right inline
///                               input via `startsWith`)
///   - `DatabaseError(msg)`    → `database`
impl From<TransactionError> for ApiError {
    fn from(err: TransactionError) -> Self {
        match err {
            TransactionError::NotFound => ApiError::not_found(ENTITY_LABEL),
            TransactionError::ValidationError(msg) => ApiError::validation(msg),
            TransactionError::DatabaseError(msg) => ApiError::database(msg),
            TransactionError::TransferSameAccount => ApiError::transfer_same_account(),
            TransactionError::Category1HasDetails => ApiError::category1_has_details(),
            TransactionError::AccountRequired => ApiError::account_required(),
            TransactionError::CancellationNotAllowed => ApiError::cancellation_not_allowed(),
            TransactionError::CancellationDateBeforeExpense => {
                ApiError::cancellation_date_before_expense()
            }
            TransactionError::CancellationLocked => ApiError::cancellation_locked(),
        }
    }
}

/// Whether the account the category needs is left as the NONE account: an
/// EXPENSE needs FROM, an INCOME needs TO and a TRANSFER needs both. Such a
/// row counts as an expense or income but moves no account balance, since
/// the dashboard hides NONE. Shared with the recurring rule write path.
pub(crate) fn missing_required_account(category1_code: &str, from: &str, to: &str) -> bool {
    let from_missing = from == consts::NONE_ACCOUNT_CODE;
    let to_missing = to == consts::NONE_ACCOUNT_CODE;
    match category1_code {
        "EXPENSE" => from_missing,
        "INCOME" => to_missing,
        "TRANSFER" => from_missing || to_missing,
        _ => false,
    }
}

/// MEMOS.MEMO_TEXT length guard, shared by the header and detail paths.
fn validate_memo_length(memo_text: &str) -> Result<(), TransactionError> {
    validation::validate_max_chars("Memo", memo_text, consts::MAX_MEMO_LEN)
        .map_err(TransactionError::ValidationError)
}

/// A detail always carries its header's category1: its category2/3 belong
/// to it, and aggregation groups details by it (latent-audit M2).
fn ensure_detail_category1_matches(
    detail_category1: &str,
    header_category1: &str,
) -> Result<(), TransactionError> {
    if detail_category1 != header_category1 {
        return Err(TransactionError::ValidationError(
            "Detail category must match the transaction's category".to_string(),
        ));
    }
    Ok(())
}

/// TRANSACTIONS_DETAIL.ITEM_NAME length guard.
fn validate_item_name_length(item_name: &str) -> Result<(), TransactionError> {
    validation::validate_max_chars("Item name", item_name, consts::MAX_ITEM_NAME_LEN)
        .map_err(TransactionError::ValidationError)
}

// `escape_like_pattern` lives in `crate::services::like_escape` now
// (Fable-5 review #23 extracted it so `product::search_products_by_name`
// can share the same escape contract with `LIKE ? ESCAPE '\'`).

/// Result of `recalculate_all_transaction_totals`. The frontend uses this to
/// tell the user how much work was actually done and where the safety-net
/// backup ended up, so they can roll back later from a single button click.
#[derive(Debug, Serialize, Deserialize)]
pub struct RecalcSummary {
    /// Number of headers the recalc walked.
    pub total_headers: i64,
    /// Headers whose `TAX_ROUNDING_TYPE` / `TAX_INCLUDED_TYPE` were corrected
    /// to a pattern that matched the existing `TOTAL_AMOUNT`. The total is
    /// preserved verbatim because the user-entered value is the source of
    /// truth for these legacy rows.
    pub settings_corrected: i64,
    /// Headers where no pattern matched the existing `TOTAL_AMOUNT`, so the
    /// total was overwritten with the value computed from the existing
    /// rounding/included settings.
    pub total_overwritten: i64,
    /// Headers that already match: existing settings produce the existing
    /// total. No write happened.
    pub skipped: i64,
    /// Absolute path of the file backup taken before the recalculation
    /// started. Returned to the frontend so the rollback flow can pass it
    /// straight back to `restore_totals_from_backup`.
    pub backup_path: String,
    /// Per-header change log, ordered by `TRANSACTION_DATE`. Headers with
    /// no change are omitted; the user only ever sees rows that actually
    /// moved.
    pub changes: Vec<RecalcChangeEntry>,
}

/// One row of the change log returned by `recalculate_all_transaction_totals`.
///
/// `TRANSACTION_ID` is intentionally absent: it does not appear anywhere in
/// the regular UI, so identifying a row by `(TRANSACTION_DATE, TOTAL_AMOUNT)`
/// — with the per-detail amounts as a tiebreaker when those collide — is
/// what the user can actually map back to a transaction they recognise.
#[derive(Debug, Serialize, Deserialize)]
pub struct RecalcChangeEntry {
    pub transaction_date: String,
    /// Per-detail `AMOUNT` values, in DETAIL_ID order. Acts as the tiebreaker
    /// when (date, total) alone does not uniquely identify a header.
    pub detail_amounts: Vec<i64>,
    pub total_amount_before: i64,
    pub total_amount_after: i64,
    pub tax_rounding_type_before: i64,
    pub tax_rounding_type_after: i64,
    pub tax_included_type_before: i64,
    pub tax_included_type_after: i64,
    /// One of "settings_corrected" | "total_overwritten".
    pub change_type: String,
}

/// The header columns a bulk recalc may change, as one comparable tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct RecalcHeaderState {
    total_amount: i64,
    tax_rounding_type: i64,
    tax_included_type: i64,
}

/// One header the recalc changed: the state it found and the state it wrote.
#[derive(Debug, Serialize, Deserialize)]
struct RecalcJournalEntry {
    transaction_id: i64,
    before: RecalcHeaderState,
    after: RecalcHeaderState,
}

/// Change journal written next to the recalc backup
/// (`<backup>.changes.json`). `restore_totals_from_backup` replays it in
/// reverse: only the headers the recalc actually changed are reverted — all
/// three columns — and only while they still hold the value the recalc
/// wrote, so edits made after the recalc survive (latent-audit M9).
#[derive(Debug, Serialize, Deserialize)]
struct RecalcJournal {
    user_id: i64,
    changes: Vec<RecalcJournalEntry>,
}

/// Path of the change journal that belongs to a recalc backup file.
fn recalc_journal_path(backup_path: &std::path::Path) -> std::path::PathBuf {
    let mut name = backup_path.as_os_str().to_os_string();
    name.push(".changes.json");
    std::path::PathBuf::from(name)
}

/// Result of `restore_totals_from_backup`. Reports how many header rows
/// actually had their `TOTAL_AMOUNT` reverted to the backup value.
#[derive(Debug, Serialize, Deserialize)]
pub struct RestoreSummary {
    pub restored: i64,
}

/// Per-detail input for `calculate_recommended_total`.
///
/// Mirrors the columns the calculation reads from `TRANSACTIONS_DETAIL`. The
/// struct is kept deliberately tiny — it holds *only* the fields that drive
/// the tax classification and gross-up — so the calculation function can be
/// exercised from unit tests without faking out a full detail row.
#[derive(Debug, Clone, Copy)]
pub struct DetailForRecalc {
    pub amount: i64,
    pub amount_including_tax: Option<i64>,
    pub tax_rate: i64,
}

/// Validate a transaction datetime as a real `YYYY-MM-DD HH:MM:SS` value
/// (latent-audit L8). Only the length used to be checked, so strings such as
/// "2024-13-45 99:99:99" were stored and broke the date-string comparisons
/// the list filters rely on.
fn validate_transaction_datetime(value: &str) -> Result<(), TransactionError> {
    let well_formed = value.len() == 19
        && chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").is_ok();
    if well_formed {
        Ok(())
    } else {
        Err(TransactionError::ValidationError(
            "Invalid datetime format. Use YYYY-MM-DD HH:MM:SS".to_string(),
        ))
    }
}

/// Whether an optional SHOP_ID / PRODUCT_ID reference is usable by
/// `user_id`: `None`, or a row owned by that user. The FKs only check that
/// some row exists, so without this another user's shop / product could be
/// linked, and its name then shown on this user's rows (latent-audit L2).
/// `exists_sql` is `SHOP_EXISTS_FOR_USER` or `PRODUCT_EXISTS_FOR_USER`.
pub(crate) async fn owned_by_user(
    pool: &SqlitePool,
    exists_sql: &str,
    user_id: i64,
    id: Option<i64>,
) -> Result<bool, sqlx::Error> {
    let Some(id) = id else {
        return Ok(true);
    };
    let found: Option<i64> = sqlx::query_scalar(exists_sql)
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    Ok(found.is_some())
}

/// Round an amount expressed in 1/100ths of a yen back to whole yen under
/// the given `TAX_ROUNDING_TYPE`. All inputs are non-negative (AMOUNT and
/// TAX_RATE are validated `>= 0`), so integer division is floor.
///
/// - `0` → floor (`TAX_ROUND_DOWN`)
/// - `1` → half-away-from-zero (`TAX_ROUND_HALF_UP`)
/// - `2` → ceil (`TAX_ROUND_UP`)
///
/// Anything else falls back to floor, matching the SQL `ELSE` arm in
/// `services::aggregation::build_detail_query`.
fn round_hundredths(hundredths: i64, tax_rounding_type: i64) -> i64 {
    match tax_rounding_type {
        consts::TAX_ROUND_DOWN => hundredths / 100,
        consts::TAX_ROUND_HALF_UP => (hundredths + 50) / 100,
        consts::TAX_ROUND_UP => (hundredths + 99) / 100,
        _ => hundredths / 100,
    }
}

/// The tax-included amount of one detail row.
///
/// `AMOUNT` is always tax-excluded (owner decision 2026-09-26), so the
/// tax-included figure is `AMOUNT_INCLUDING_TAX`. When that column is
/// missing — `NULL`, or the `0` empty-input sentinel on a non-zero row —
/// it is derived from `AMOUNT` and `TAX_RATE` under the header's rounding
/// mode. The startup migration backfills legacy rows, so the fallback only
/// covers rows written later through the `Option` API.
fn detail_included_amount(detail: &DetailForRecalc, tax_rounding_type: i64) -> i64 {
    match detail.amount_including_tax {
        Some(included) if !(included == 0 && detail.amount > 0) => included,
        _ => detail.amount + round_hundredths(detail.amount * detail.tax_rate, tax_rounding_type),
    }
}

/// Compute the recommended `TOTAL_AMOUNT` of a **tax-excluded** header from
/// its detail rows and the header's `TAX_ROUNDING_TYPE`.
///
/// `AMOUNT` is always tax-excluded, so for each tax rate present the
/// amounts are summed first and grossed up by `(100 + rate) / 100` second,
/// with the rounding rule applied exactly once per rate — never per detail,
/// which is the accumulation error v1.x carried. The integer slices are then
/// summed. The shape mirrors the pre-tax branch of `build_detail_query` in
/// `services::aggregation`.
///
/// There is deliberately no "`AMOUNT == AMOUNT_INCLUDING_TAX` means already
/// included" short-circuit: a small row whose tax rounds to 0 yen would match
/// it and silently skip the gross-up (latent-audit L1).
pub fn calculate_recommended_total(
    details: &[DetailForRecalc],
    tax_rounding_type: i64,
) -> i64 {
    use std::collections::HashMap;

    let mut pretax_by_rate: HashMap<i64, i64> = HashMap::new();
    for d in details {
        *pretax_by_rate.entry(d.tax_rate).or_insert(0) += d.amount;
    }

    pretax_by_rate
        .into_iter()
        .map(|(rate, pretax)| round_hundredths(pretax * (100 + rate), tax_rounding_type))
        .sum()
}

/// Compute the header total under an explicit `(tax_rounding, tax_included)`
/// pair.
///
/// - Tax-included header: the per-row tax-included amounts are summed
///   verbatim (see `detail_included_amount`), since each row's price already
///   carries its own tax.
/// - Tax-excluded header: delegates to `calculate_recommended_total`.
pub fn calculate_recommended_total_with_settings(
    details: &[DetailForRecalc],
    tax_rounding_type: i64,
    tax_included_type: i64,
) -> i64 {
    if tax_included_type == consts::TAX_INCLUDED {
        details
            .iter()
            .map(|d| detail_included_amount(d, tax_rounding_type))
            .sum()
    } else {
        calculate_recommended_total(details, tax_rounding_type)
    }
}

/// Find the first `(tax_rounding_type, tax_included_type)` pattern that
/// reproduces `target_total` from `details`. Returns `None` when no pattern
/// fits, in which case the bulk-recalc flow falls back to overwriting the
/// total with whatever the existing settings produce.
///
/// The caller-supplied `preferred` pair (the header's currently-stored
/// `(rounding, included)`) is always tried first: whenever the existing
/// settings already reproduce `target_total` — a very common case for
/// receipts whose total has no fractional part to round — the function
/// returns them verbatim so the bulk-recalc flow can skip the header
/// instead of silently rewriting the tax setting columns.
///
/// Fable-5 review #2 — without the preferred-first check, a header
/// saved as `HALF_UP + EXCLUDED` with a round-cent detail (e.g. 500円
/// at 10 % = 550円 exactly) matched the first PATTERNS entry, which is
/// `FLOOR + EXCLUDED`, and every bulk recalc silently downgraded the
/// user's chosen rounding mode to FLOOR.
///
/// If the preferred pair doesn't fit, the fallback tries these patterns
/// in priority order (the order matches what shopkeepers actually do —
/// floor or half-up dominate, ceil is rare — so "first match wins" lands
/// on the most plausible setting):
///
///   1. tax-excluded + floor       (TAX_ROUND_DOWN)
///   2. tax-excluded + half-up     (TAX_ROUND_HALF_UP)
///   3. tax-excluded + ceil        (TAX_ROUND_UP)
///   4. tax-included               (the rounding column only matters for
///      rows missing `AMOUNT_INCLUDING_TAX`; we report it back as
///      `TAX_ROUND_DOWN` so the caller has a stable value to write)
fn find_matching_pattern(
    details: &[DetailForRecalc],
    target_total: i64,
    preferred: (i64, i64),
) -> Option<(i64, i64)> {
    // Try the header's current settings first (Fable-5 #2).
    let (pref_rounding, pref_included) = preferred;
    if calculate_recommended_total_with_settings(details, pref_rounding, pref_included)
        == target_total
    {
        return Some(preferred);
    }

    const PATTERNS: [(i64, i64); 4] = [
        (consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED),
        (consts::TAX_ROUND_HALF_UP, consts::TAX_EXCLUDED),
        (consts::TAX_ROUND_UP, consts::TAX_EXCLUDED),
        (consts::TAX_ROUND_DOWN, consts::TAX_INCLUDED),
    ];
    for (rounding, included) in PATTERNS {
        // Skip re-evaluating the preferred pair we already tried.
        if (rounding, included) == preferred {
            continue;
        }
        if calculate_recommended_total_with_settings(details, rounding, included) == target_total {
            return Some((rounding, included));
        }
    }
    None
}

impl TransactionService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Add a new transaction header with save request
    pub async fn save_transaction_header(
        &self,
        user_id: i64,
        request: SaveTransactionRequest,
    ) -> Result<i64, TransactionError> {
        // Validate datetime format (YYYY-MM-DD HH:MM:SS)
        validate_transaction_datetime(&request.transaction_date)?;

        // The shop must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::SHOP_EXISTS_FOR_USER, user_id, request.shop_id).await? {
            return Err(TransactionError::ValidationError("Shop not found".to_string()));
        }

        // Validate amount (0 is allowed)
        if request.total_amount < 0 || request.total_amount > 999_999_999 {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rounding type using constants
        if request.tax_rounding_type != consts::TAX_ROUND_DOWN
            && request.tax_rounding_type != consts::TAX_ROUND_HALF_UP
            && request.tax_rounding_type != consts::TAX_ROUND_UP
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax rounding type".to_string(),
            ));
        }

        // Validate tax included type using constants. CodeRabbit on #125
        // — without this guard, an unknown value (e.g. 99) can be
        // written to `TAX_INCLUDED_TYPE` and later handed to
        // `find_matching_pattern` as `preferred`; the preferred-first
        // check would then preserve the bogus value across bulk recalc
        // instead of correcting it.
        if request.tax_included_type != consts::TAX_INCLUDED
            && request.tax_included_type != consts::TAX_EXCLUDED
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax included type".to_string(),
            ));
        }

        // IS_SCHEDULED is a 0/1 flag. CodeRabbit on #144 — any other value
        // (e.g. 2) would be stored verbatim, and since the regular list only
        // shows IS_SCHEDULED = 0 rows, the transaction would vanish from it.
        if !matches!(request.is_scheduled, None | Some(0) | Some(1)) {
            return Err(TransactionError::ValidationError(
                "Invalid scheduled flag".to_string(),
            ));
        }

        // Fable-5 review #20 — TRANSFER with the same FROM and TO
        // account is meaningless (net movement is zero) and used to
        // sneak through both entry points. The dashboard-side
        // `ACCOUNT_BALANCES_AS_OF` CASE evaluates the +TO arm before
        // the -FROM arm and stops at first match, so the row was
        // silently counted as a one-sided credit and inflated the
        // account balance by the transfer amount. Reject the write
        // outright; the CASE was made symmetric in the same PR as a
        // second line of defence for legacy rows.
        if missing_required_account(
            &request.category1_code,
            &request.from_account_code,
            &request.to_account_code,
        ) {
            return Err(TransactionError::AccountRequired);
        }
        if request.category1_code == "TRANSFER"
            && request.from_account_code == request.to_account_code
        {
            return Err(TransactionError::TransferSameAccount);
        }

        // Fable-5 review #6 — the two writes below (MEMO insert +
        // TRANSACTION_HEADER_INSERT) used to run on separate pool
        // connections. If the HEADER_INSERT tripped a FK
        // (`SHOP_ID`, `FROM_ACCOUNT_CODE`, `TO_ACCOUNT_CODE`) after
        // the MEMO had already committed, the MEMO row was orphaned
        // forever with no cleanup path — every retry against the
        // same broken input inflated the MEMOS table by one more
        // dead row. Wrapping both writes in a single tx (and
        // routing through `get_or_create_memo_id_in_tx` so the memo
        // text is deduped against any existing row) fixes both: the
        // MEMO insert only becomes visible when the HEADER insert
        // also succeeds, and duplicate memo bodies collapse onto one
        // MEMOS row the way `add_transaction_detail` already does
        // (Fable-5 #7, PR #130).
        let mut tx = self.pool.begin().await?;

        let memo_id = Self::get_or_create_memo_id_in_tx(
            &mut tx,
            user_id,
            request.memo.as_deref(),
        )
        .await?;

        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_INSERT)
            .bind(user_id)
            .bind(request.shop_id)
            .bind(&request.transaction_date)
            .bind(&request.category1_code)
            .bind(&request.from_account_code)
            .bind(&request.to_account_code)
            .bind(request.total_amount)
            .bind(request.tax_rounding_type)
            .bind(request.tax_included_type)
            .bind(memo_id)
            .bind(request.is_scheduled.unwrap_or(0))
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(result.last_insert_rowid())
    }

    /// Get transaction header by ID
    pub async fn get_transaction_header(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<TransactionHeader, TransactionError> {
        let header = sqlx::query_as::<_, TransactionHeader>(sql_queries::TRANSACTION_HEADER_GET_BY_ID)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        header.ok_or(TransactionError::NotFound)
    }

    /// Get transaction header by ID with memo text
    pub async fn get_transaction_header_with_memo(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<(TransactionHeader, Option<String>), TransactionError> {
        let row = sqlx::query(sql_queries::TRANSACTION_HEADER_GET_BY_ID_WITH_MEMO)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        if let Some(row) = row {
            let header = TransactionHeader {
                transaction_id: row.get(0),
                user_id: row.get(1),
                shop_id: row.get(2),
                transaction_date: row.get(3),
                category1_code: row.get(4),
                from_account_code: row.get(5),
                to_account_code: row.get(6),
                total_amount: row.get(7),
                tax_rounding_type: row.get(8),
                tax_included_type: row.get(9),
                memo_id: row.get(10),
                is_disabled: row.get(11),
                is_scheduled: row.get(12),
                entry_dt: row.get(13),
                update_dt: row.get(14),
            };
            let memo_text: Option<String> = row.get(15);
            Ok((header, memo_text))
        } else {
            Err(TransactionError::NotFound)
        }
    }

    /// Get transactions with filters and pagination. `lang_code` picks the
    /// CATEGORY1 display name (latent-scan2 M8).
    pub async fn get_transactions(
        &self,
        user_id: i64,
        start_date: Option<&str>,
        end_date: Option<&str>,
        category1_code: Option<&str>,
        category2_code: Option<&str>,
        category3_code: Option<&str>,
        min_amount: Option<i64>,
        max_amount: Option<i64>,
        keyword: Option<&str>,
        include_scheduled: bool,
        page: i64,
        per_page: i64,
        lang_code: &str,
    ) -> Result<TransactionListResponse, TransactionError> {
        // Clamp pagination input: per_page = 0 would divide by zero below and
        // negative values would produce a negative OFFSET.
        let page = page.max(1);
        let per_page = per_page.clamp(1, MAX_PER_PAGE);

        // Build WHERE clauses (with table alias 't.')
        let mut where_clauses = vec!["t.USER_ID = ?".to_string()];
        let mut params: Vec<String> = vec![user_id.to_string()];

        // Exclude scheduled transactions by default. When the user opts in,
        // every IS_SCHEDULED row is shown, including each occurrence of a
        // recurring rule — the date filter (TRANSACTION_DATE BETWEEN ...)
        // is what scopes the visible window. Group membership of recurring
        // occurrences is preserved through RULE_ID, not through any
        // representative-row trick that would have to be maintained on
        // every confirm/delete.
        if !include_scheduled {
            where_clauses.push("t.IS_SCHEDULED = 0".to_string());
        }

        if let Some(start) = start_date {
            where_clauses.push("t.TRANSACTION_DATE >= ?".to_string());
            params.push(start.to_string());
        }

        if let Some(end) = end_date {
            where_clauses.push("t.TRANSACTION_DATE <= ?".to_string());
            // TRANSACTION_DATE is stored as 'YYYY-MM-DD HH:MM:SS' but the UI's
            // <input type="date"> sends bare 'YYYY-MM-DD', which under string
            // comparison drops every same-day timestamp. Anchor to end-of-day
            // so the boundary day is included.
            let normalized = if end.len() == 10 {
                format!("{} 23:59:59", end)
            } else {
                end.to_string()
            };
            params.push(normalized);
        }

        if let Some(cat1) = category1_code {
            if !cat1.is_empty() {
                where_clauses.push("t.CATEGORY1_CODE = ?".to_string());
                params.push(cat1.to_string());
            }
        }

        // CATEGORY2_CODE / CATEGORY3_CODE live on TRANSACTIONS_DETAIL, so filter
        // via EXISTS to keep the header row count stable (no DISTINCT needed).
        if let Some(cat2) = category2_code {
            if !cat2.is_empty() {
                where_clauses.push(
                    "EXISTS (SELECT 1 FROM TRANSACTIONS_DETAIL td \
                     WHERE td.USER_ID = t.USER_ID \
                       AND td.TRANSACTION_ID = t.TRANSACTION_ID \
                       AND td.CATEGORY2_CODE = ?)"
                        .to_string(),
                );
                params.push(cat2.to_string());
            }
        }

        if let Some(cat3) = category3_code {
            if !cat3.is_empty() {
                where_clauses.push(
                    "EXISTS (SELECT 1 FROM TRANSACTIONS_DETAIL td \
                     WHERE td.USER_ID = t.USER_ID \
                       AND td.TRANSACTION_ID = t.TRANSACTION_ID \
                       AND td.CATEGORY3_CODE = ?)"
                        .to_string(),
                );
                params.push(cat3.to_string());
            }
        }

        if let Some(min) = min_amount {
            where_clauses.push("t.TOTAL_AMOUNT >= ?".to_string());
            params.push(min.to_string());
        }

        if let Some(max) = max_amount {
            where_clauses.push("t.TOTAL_AMOUNT <= ?".to_string());
            params.push(max.to_string());
        }

        // Keyword: substring match against memo text on the header row and on
        // any detail row of the same header. MEMO_TEXT is user-supplied so we
        // escape LIKE metacharacters and bind the same pattern twice.
        if let Some(kw) = keyword {
            let kw = kw.trim();
            if !kw.is_empty() {
                let pattern = format!("%{}%", escape_like_pattern(kw));
                where_clauses.push(sql_queries::TRANSACTION_KEYWORD_MEMO_FILTER.to_string());
                params.push(pattern.clone());
                params.push(pattern);
            }
        }

        let where_clause = where_clauses.join(" AND ");

        // Get total count
        let count_query = format!("{}{}", sql_queries::TRANSACTION_COUNT_BASE, where_clause);
        let mut count_stmt = sqlx::query(&count_query);
        for param in &params {
            count_stmt = count_stmt.bind(param);
        }
        let total_count: i64 = count_stmt
            .fetch_one(&self.pool)
            .await?
            .get(0);

        // Calculate pagination
        let offset = (page - 1) * per_page;
        let total_pages = (total_count + per_page - 1) / per_page;

        // Get transactions
        let query = format!(
            "{}{}{} LIMIT ? OFFSET ?",
            sql_queries::TRANSACTION_LIST_BASE,
            where_clause,
            sql_queries::TRANSACTION_LIST_ORDER
        );
        
        let mut stmt = sqlx::query_as::<_, Transaction>(&query).bind(lang_code);
        for param in &params {
            stmt = stmt.bind(param);
        }
        stmt = stmt.bind(per_page).bind(offset);
        
        let transactions = stmt.fetch_all(&self.pool).await?;

        Ok(TransactionListResponse {
            transactions,
            total_count,
            page,
            per_page,
            total_pages,
        })
    }

    /// Delete a transaction.
    ///
    /// In a cancelled pair: deleting the refund undoes the cancellation (the
    /// pair row goes with it, by FK cascade, and the expense counts again).
    /// Deleting the expense also deletes its refund, which the app created
    /// for it and which would otherwise stay behind as a plain income.
    pub async fn delete_transaction(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<(), TransactionError> {
        let mut tx = self.pool.begin().await?;

        let pair = sqlx::query(sql_queries::TRANSACTION_CANCELLATION_FIND_BY_TRANSACTION)
            .bind(user_id)
            .bind(transaction_id)
            .bind(transaction_id)
            .fetch_optional(&mut *tx)
            .await?;
        let refund_to_delete = pair.and_then(|row| {
            let expense_id: i64 = row.get("EXPENSE_TRANSACTION_ID");
            let refund_id: i64 = row.get("REFUND_TRANSACTION_ID");
            (expense_id == transaction_id).then_some(refund_id)
        });

        let result = sqlx::query(sql_queries::TRANSACTION_DELETE)
            .bind(user_id)
            .bind(transaction_id)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        if let Some(refund_id) = refund_to_delete {
            sqlx::query(sql_queries::TRANSACTION_DELETE)
                .bind(user_id)
                .bind(refund_id)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    /// The cancelled pair `transaction_id` belongs to, as
    /// `(expense id, refund id)`, if any.
    async fn find_cancellation(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<Option<(i64, i64)>, TransactionError> {
        let row = sqlx::query(sql_queries::TRANSACTION_CANCELLATION_FIND_BY_TRANSACTION)
            .bind(user_id)
            .bind(transaction_id)
            .bind(transaction_id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| (r.get("EXPENSE_TRANSACTION_ID"), r.get("REFUND_TRANSACTION_ID"))))
    }

    /// Cancel an actual expense as a whole: create the refund (an INCOME of
    /// the same total, into the account the expense was paid from, on
    /// `refund_date`) and record the pair. Both rows then drop out of every
    /// aggregation; account balances keep them, where they net to 0.
    /// Partial refunds are not supported. Returns the refund's transaction id.
    pub async fn cancel_transaction(
        &self,
        user_id: i64,
        expense_transaction_id: i64,
        refund_date: &str,
    ) -> Result<i64, TransactionError> {
        validate_transaction_datetime(refund_date)?;

        let mut tx = self.pool.begin().await?;

        let expense = sqlx::query_as::<_, TransactionHeader>(sql_queries::TRANSACTION_HEADER_GET_BY_ID)
            .bind(expense_transaction_id)
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(TransactionError::NotFound)?;

        if expense.category1_code != "EXPENSE"
            || expense.is_scheduled != 0
            || expense.from_account_code == consts::NONE_ACCOUNT_CODE
        {
            return Err(TransactionError::CancellationNotAllowed);
        }
        let in_pair = sqlx::query(sql_queries::TRANSACTION_CANCELLATION_FIND_BY_TRANSACTION)
            .bind(user_id)
            .bind(expense_transaction_id)
            .bind(expense_transaction_id)
            .fetch_optional(&mut *tx)
            .await?
            .is_some();
        if in_pair {
            return Err(TransactionError::CancellationNotAllowed);
        }
        // Both are "YYYY-MM-DD HH:MM:SS", so the text order is the time order.
        if refund_date < expense.transaction_date.as_str() {
            return Err(TransactionError::CancellationDateBeforeExpense);
        }

        let refund = sqlx::query(sql_queries::TRANSACTION_HEADER_INSERT)
            .bind(user_id)
            .bind(expense.shop_id)
            .bind(refund_date)
            .bind("INCOME")
            .bind(consts::NONE_ACCOUNT_CODE)
            .bind(&expense.from_account_code)
            .bind(expense.total_amount)
            .bind(expense.tax_rounding_type)
            .bind(expense.tax_included_type)
            .bind(None::<i64>)
            .bind(0_i64)
            .execute(&mut *tx)
            .await?;
        let refund_id = refund.last_insert_rowid();

        sqlx::query(sql_queries::TRANSACTION_CANCELLATION_INSERT)
            .bind(user_id)
            .bind(expense_transaction_id)
            .bind(refund_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(refund_id)
    }

    /// Confirm a scheduled transaction (set IS_SCHEDULED from 1 to 0)
    pub async fn confirm_scheduled_transaction(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<(), TransactionError> {
        // A scheduled header saved before the account check can lack the
        // account its category needs; confirming it would make an actual
        // transaction that moves no account balance. The user chooses the
        // account with Edit first.
        let header = self.get_transaction_header(user_id, transaction_id).await?;
        if missing_required_account(
            &header.category1_code,
            &header.from_account_code,
            &header.to_account_code,
        ) {
            return Err(TransactionError::AccountRequired);
        }

        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_CONFIRM_SCHEDULED)
            .bind(transaction_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        Ok(())
    }

    /// Helper function to get or create memo_id for memo text.
    /// Returns memo_id if memo text is provided, None if empty.
    ///
    /// Runs its own single-connection lookup/insert. Callers that need
    /// atomicity with a subsequent row insert (add_transaction_detail,
    /// see Fable-5 #7) should use [`get_or_create_memo_id_in_tx`]
    /// instead so the MEMO row and the referrer row commit together
    /// and a mid-flight failure cannot orphan the MEMO.
    async fn get_or_create_memo_id(
        &self,
        user_id: i64,
        memo_text: Option<&str>,
    ) -> Result<Option<i64>, TransactionError> {
        let mut tx = self.pool.begin().await?;
        let memo_id = Self::get_or_create_memo_id_in_tx(&mut tx, user_id, memo_text).await?;
        tx.commit().await?;
        Ok(memo_id)
    }

    /// Same as [`get_or_create_memo_id`] but reuses an existing
    /// transaction so the MEMO lookup / insert commits together with
    /// whatever the caller does next. Fable-5 #7: without this, an
    /// `add_transaction_detail` that inserts the MEMO on the pool then
    /// hits an FK error on `TRANSACTIONS_DETAIL_INSERT_FULL` leaves the
    /// MEMO row behind for good — the two writes need to be one tx.
    async fn get_or_create_memo_id_in_tx<'c>(
        tx: &mut sqlx::Transaction<'c, sqlx::Sqlite>,
        user_id: i64,
        memo_text: Option<&str>,
    ) -> Result<Option<i64>, TransactionError> {
        let memo_text = match memo_text {
            Some(text) => text.trim(),
            None => return Ok(None),
        };

        if memo_text.is_empty() {
            // Empty memo - return None (memo_id will be NULL)
            return Ok(None);
        }

        validate_memo_length(memo_text)?;

        // Check if memo with same text already exists.
        let existing_memo = sqlx::query(sql_queries::MEMO_FIND_BY_TEXT)
            .bind(user_id)
            .bind(memo_text)
            .fetch_optional(&mut **tx)
            .await?;

        if let Some(row) = existing_memo {
            Ok(Some(row.get(0)))
        } else {
            // Create new memo inside the caller's tx.
            let result = sqlx::query(sql_queries::MEMO_INSERT)
                .bind(user_id)
                .bind(memo_text)
                .execute(&mut **tx)
                .await?;
            Ok(Some(result.last_insert_rowid()))
        }
    }

    /// Total references to a memo across TRANSACTIONS_HEADER,
    /// TRANSACTIONS_DETAIL, RECURRING_RULES, and RECURRING_RULE_DETAILS.
    /// A memo is considered shared when this exceeds the caller's own
    /// reference (typically shared > 1 for updates, or leftover > 0 after
    /// the caller already released its reference).
    async fn memo_usage_count(&self, memo_id: i64) -> Result<i64, TransactionError> {
        Self::memo_usage_count_on(&self.pool, memo_id).await
    }

    /// [`memo_usage_count`] on any executor, so a caller can count inside its
    /// own transaction.
    async fn memo_usage_count_on<'e, E>(executor: E, memo_id: i64) -> Result<i64, TransactionError>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        let count: i64 = sqlx::query_scalar(sql_queries::MEMO_COUNT_USAGE)
            .bind(memo_id)
            .bind(memo_id)
            .bind(memo_id)
            .bind(memo_id)
            .fetch_one(executor)
            .await?;
        Ok(count)
    }

    /// Helper function to get memo_id for update (handles shared memo_id case)
    async fn get_memo_id_for_update(
        &self,
        user_id: i64,
        memo_text: Option<&str>,
        current_memo_id: Option<i64>,
    ) -> Result<Option<i64>, TransactionError> {
        let memo_text = match memo_text {
            Some(text) => text.trim(),
            None => return Ok(None),
        };

        if memo_text.is_empty() {
            // Empty memo - return None (memo_id will be NULL)
            return Ok(None);
        }

        validate_memo_length(memo_text)?;

        // Check if current memo_id is shared with other transactions
        let is_shared = if let Some(memo_id) = current_memo_id {
            self.memo_usage_count(memo_id).await? > 1
        } else {
            false
        };

        if is_shared {
            // Current memo_id is shared - create new memo_id
            // Check if memo with same text already exists
            let existing_memo = sqlx::query(sql_queries::MEMO_FIND_BY_TEXT)
                .bind(user_id)
                .bind(memo_text)
                .fetch_optional(&self.pool)
                .await?;

            if let Some(row) = existing_memo {
                Ok(Some(row.get(0)))
            } else {
                // Create new memo
                let result = sqlx::query(sql_queries::MEMO_INSERT)
                    .bind(user_id)
                    .bind(memo_text)
                    .execute(&self.pool)
                    .await?;
                Ok(Some(result.last_insert_rowid()))
            }
        } else {
            // Current memo_id is not shared - can reuse or create new
            self.get_or_create_memo_id(user_id, Some(memo_text)).await
        }
    }

    /// Update a single transaction header
    pub async fn update_transaction_header(
        &self,
        user_id: i64,
        transaction_id: i64,
        request: SaveTransactionRequest,
    ) -> Result<(), TransactionError> {
        // Validate datetime format (YYYY-MM-DD HH:MM:SS)
        validate_transaction_datetime(&request.transaction_date)?;

        // The shop must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::SHOP_EXISTS_FOR_USER, user_id, request.shop_id).await? {
            return Err(TransactionError::ValidationError("Shop not found".to_string()));
        }

        // Validate amount (0 is allowed)
        if request.total_amount < 0 || request.total_amount > 999_999_999 {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rounding type using constants
        if request.tax_rounding_type != consts::TAX_ROUND_DOWN
            && request.tax_rounding_type != consts::TAX_ROUND_HALF_UP
            && request.tax_rounding_type != consts::TAX_ROUND_UP
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax rounding type".to_string(),
            ));
        }

        // Validate tax included type using constants. CodeRabbit on #125
        // — without this guard, an unknown value (e.g. 99) can be
        // written to `TAX_INCLUDED_TYPE` and later handed to
        // `find_matching_pattern` as `preferred`; the preferred-first
        // check would then preserve the bogus value across bulk recalc
        // instead of correcting it.
        if request.tax_included_type != consts::TAX_INCLUDED
            && request.tax_included_type != consts::TAX_EXCLUDED
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax included type".to_string(),
            ));
        }

        // IS_SCHEDULED is a 0/1 flag. CodeRabbit on #144 — any other value
        // (e.g. 2) would be stored verbatim, and since the regular list only
        // shows IS_SCHEDULED = 0 rows, the transaction would vanish from it.
        if !matches!(request.is_scheduled, None | Some(0) | Some(1)) {
            return Err(TransactionError::ValidationError(
                "Invalid scheduled flag".to_string(),
            ));
        }

        // Fable-5 review #20 — TRANSFER with the same FROM and TO
        // account is meaningless (net movement is zero) and used to
        // sneak through both entry points. The dashboard-side
        // `ACCOUNT_BALANCES_AS_OF` CASE evaluates the +TO arm before
        // the -FROM arm and stops at first match, so the row was
        // silently counted as a one-sided credit and inflated the
        // account balance by the transfer amount. Reject the write
        // outright; the CASE was made symmetric in the same PR as a
        // second line of defence for legacy rows.
        if missing_required_account(
            &request.category1_code,
            &request.from_account_code,
            &request.to_account_code,
        ) {
            return Err(TransactionError::AccountRequired);
        }
        if request.category1_code == "TRANSFER"
            && request.from_account_code == request.to_account_code
        {
            return Err(TransactionError::TransferSameAccount);
        }

        // Get current transaction header to check current memo_id
        let current_header = self.get_transaction_header(user_id, transaction_id).await?;

        // A transaction in a cancelled pair keeps what makes it a whole
        // refund of the other: the same total, its category, the account
        // the money left and came back to, actual (not scheduled), and the
        // refund not before the expense. Memo, shop, tax settings and a date
        // that keeps that order can still change.
        if let Some((expense_id, refund_id)) =
            self.find_cancellation(user_id, transaction_id).await?
        {
            let locked_field_changed = request.total_amount != current_header.total_amount
                || request.category1_code != current_header.category1_code
                || request.from_account_code != current_header.from_account_code
                || request.to_account_code != current_header.to_account_code
                || request.is_scheduled.unwrap_or(current_header.is_scheduled)
                    != current_header.is_scheduled;
            if locked_field_changed {
                return Err(TransactionError::CancellationLocked);
            }
            let partner_id = if transaction_id == expense_id { refund_id } else { expense_id };
            let partner = self.get_transaction_header(user_id, partner_id).await?;
            let (expense_date, refund_date) = if transaction_id == expense_id {
                (request.transaction_date.as_str(), partner.transaction_date.as_str())
            } else {
                (partner.transaction_date.as_str(), request.transaction_date.as_str())
            };
            if refund_date < expense_date {
                return Err(TransactionError::CancellationLocked);
            }
        }


        // The details' category2/3 belong to the header's category1, so it
        // cannot change while there are details (latent-audit M2). Checked
        // before the memo is written, so a refused update leaves no memo row.
        if request.category1_code != current_header.category1_code {
            let has_details: bool =
                sqlx::query_scalar(sql_queries::TRANSACTION_HAS_DETAILS)
                    .bind(transaction_id)
                    .fetch_one(&self.pool)
                    .await?;
            if has_details {
                return Err(TransactionError::Category1HasDetails);
            }
        }

        // Get or create memo_id (handles shared memo_id case)
        let memo_id = self
            .get_memo_id_for_update(user_id, request.memo.as_deref(), current_header.memo_id)
            .await?;

        // Update transaction header
        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE)
            .bind(request.shop_id)
            .bind(&request.transaction_date)
            .bind(&request.category1_code)
            .bind(&request.from_account_code)
            .bind(&request.to_account_code)
            .bind(request.total_amount)
            .bind(request.tax_rounding_type)
            .bind(request.tax_included_type)
            .bind(memo_id)
            .bind(request.is_scheduled)
            .bind(transaction_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        Ok(())
    }

    /// Update multiple transaction headers
    pub async fn update_transaction_headers(
        &self,
        user_id: i64,
        transactions: Vec<(i64, SaveTransactionRequest)>,
    ) -> Result<(), TransactionError> {
        for (transaction_id, request) in transactions {
            self.update_transaction_header(user_id, transaction_id, request)
                .await?;
        }
        Ok(())
    }

    /// Get transaction header with related information
    pub async fn get_transaction_header_with_info(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<TransactionHeaderWithInfo, TransactionError> {
        let row = sqlx::query(sql_queries::TRANSACTION_HEADER_GET_WITH_INFO)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        match row {
            Some(row) => Ok(TransactionHeaderWithInfo {
                transaction_id: row.get("TRANSACTION_ID"),
                user_id: row.get("USER_ID"),
                shop_id: row.get("SHOP_ID"),
                shop_name: row.get("SHOP_NAME"),
                transaction_date: row.get("TRANSACTION_DATE"),
                category1_code: row.get("CATEGORY1_CODE"),
                from_account_code: row.get("FROM_ACCOUNT_CODE"),
                to_account_code: row.get("TO_ACCOUNT_CODE"),
                from_account_name: row.get("FROM_ACCOUNT_NAME"),
                to_account_name: row.get("TO_ACCOUNT_NAME"),
                total_amount: row.get("TOTAL_AMOUNT"),
                tax_rounding_type: row.get("TAX_ROUNDING_TYPE"),
                tax_included_type: row.get("TAX_INCLUDED_TYPE"),
                memo_id: row.get("MEMO_ID"),
                memo_text: row.get("MEMO_TEXT"),
                is_disabled: row.get("IS_DISABLED"),
                is_scheduled: row.get("IS_SCHEDULED"),
                entry_dt: row.get("ENTRY_DT"),
                update_dt: row.get("UPDATE_DT"),
                cancel_role: row.get("CANCEL_ROLE"),
                cancel_partner_date: row.get("CANCEL_PARTNER_DATE"),
            }),
            None => Err(TransactionError::NotFound),
        }
    }

    /// Get transaction details by transaction ID. Category names follow
    /// `lang_code` and renames (latent-scan2 M3).
    pub async fn get_transaction_details(
        &self,
        user_id: i64,
        transaction_id: i64,
        lang_code: &str,
    ) -> Result<Vec<TransactionDetailWithInfo>, TransactionError> {
        let rows = sqlx::query(sql_queries::TRANSACTION_DETAIL_GET_WITH_INFO)
            .bind(lang_code)
            .bind(lang_code)
            .bind(lang_code)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let details = rows
            .iter()
            .map(|row| TransactionDetailWithInfo {
                detail_id: row.get("DETAIL_ID"),
                transaction_id: row.get("TRANSACTION_ID"),
                user_id: row.get("USER_ID"),
                category1_code: row.get("CATEGORY1_CODE"),
                category2_code: row.get("CATEGORY2_CODE"),
                category3_code: row.get("CATEGORY3_CODE"),
                category1_name: row.get("CATEGORY1_NAME"),
                category2_name: row.get("CATEGORY2_NAME"),
                category3_name: row.get("CATEGORY3_NAME"),
                item_name: row.get("ITEM_NAME"),
                amount: row.get("AMOUNT"),
                tax_amount: row.get("TAX_AMOUNT"),
                tax_rate: row.get("TAX_RATE"),
                amount_including_tax: row.get("AMOUNT_INCLUDING_TAX"),
                product_id: row.get("PRODUCT_ID"),
                product_name: row.get("PRODUCT_NAME"),
                manufacturer_name: row.get("MANUFACTURER_NAME"),
                memo_id: row.get("MEMO_ID"),
                memo_text: row.get("MEMO_TEXT"),
                entry_dt: row.get("ENTRY_DT"),
                update_dt: row.get("UPDATE_DT"),
            })
            .collect();

        Ok(details)
    }

    /// Add a new transaction detail
    pub async fn add_transaction_detail(
        &self,
        user_id: i64,
        transaction_id: i64,
        request: SaveTransactionDetailRequest,
    ) -> Result<i64, TransactionError> {
        // Validate item name
        if request.item_name.trim().is_empty() {
            return Err(TransactionError::ValidationError(
                "Item name is required".to_string(),
            ));
        }

        validate_item_name_length(&request.item_name)?;

        // Validate amount
        if request.amount < 0 || request.amount > 999_999_999 {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rate
        if request.tax_rate < 0 || request.tax_rate > 100 {
            return Err(TransactionError::ValidationError(
                "Tax rate must be between 0 and 100".to_string(),
            ));
        }

        // Validate tax amount
        if request.tax_amount < 0 {
            return Err(TransactionError::ValidationError(
                "Tax amount cannot be negative".to_string(),
            ));
        }

        // The linked product must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::PRODUCT_EXISTS_FOR_USER, user_id, request.product_id).await? {
            return Err(TransactionError::ValidationError("Product not found".to_string()));
        }

        // Verify the parent header exists AND belongs to this user. The FK
        // on TRANSACTIONS_DETAIL.TRANSACTION_ID only checks that some header
        // row exists — it does not enforce ownership. Without this guard, a
        // request coming through direct `invoke` (bypassing the frontend
        // form) with another user's transaction_id would attach the new
        // detail to that other user's header. `update_transaction_detail` /
        // `delete_transaction_detail` already do the equivalent check via
        // `fetch_optional` on the existing detail row (see below); this
        // brings `add` to the same standard so the three CRUD paths are
        // symmetric. Runs before MEMO_INSERT so a rejected add cannot leave
        // an orphaned MEMOS row behind. Read on the pool rather than inside
        // the tx below: a read before the tx's first write would make that
        // write fail with SQLITE_BUSY_SNAPSHOT if another write landed in
        // between.
        let header_category1: String =
            sqlx::query_scalar(sql_queries::TRANSACTION_HEADER_CATEGORY1_FOR_USER)
                .bind(transaction_id)
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?
                .ok_or(TransactionError::NotFound)?;
        ensure_detail_category1_matches(&request.category1_code, &header_category1)?;

        // Fable-5 review #7 — the two writes below (MEMO insert +
        // TRANSACTIONS_DETAIL insert) used to run on separate pool
        // connections. Two things went wrong:
        //   1. Every add unconditionally inserted a fresh MEMOS row
        //      even when the user typed the same text as before, so
        //      the "shared memo" update path in
        //      `update_transaction_detail` never fired for
        //      newly-added rows.
        //   2. If the DETAIL_INSERT failed (FK, disk, cancel), the
        //      MEMO row was already committed and orphaned forever
        //      — no cleanup path.
        // Wrapping both writes in a single tx fixes both by (a) going
        // through `get_or_create_memo_id_in_tx` which dedups against
        // an existing row with the same text, and (b) guaranteeing
        // the MEMO insert only becomes visible when the DETAIL insert
        // also succeeds.
        let mut tx = self.pool.begin().await?;

        let memo_id = Self::get_or_create_memo_id_in_tx(
            &mut tx,
            user_id,
            request.memo.as_deref(),
        )
        .await?;

        let result = sqlx::query(sql_queries::TRANSACTION_DETAIL_INSERT_FULL)
            .bind(transaction_id)
            .bind(user_id)
            .bind(&request.category1_code)
            .bind(&request.category2_code)
            .bind(&request.category3_code)
            .bind(&request.item_name)
            .bind(request.amount)
            .bind(request.tax_amount)
            .bind(request.tax_rate)
            .bind(request.amount_including_tax)
            .bind(request.product_id)
            .bind(memo_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(result.last_insert_rowid())
    }

    /// Update a transaction detail
    pub async fn update_transaction_detail(
        &self,
        user_id: i64,
        detail_id: i64,
        request: SaveTransactionDetailRequest,
    ) -> Result<(), TransactionError> {
        // Validate item name
        if request.item_name.trim().is_empty() {
            return Err(TransactionError::ValidationError(
                "Item name is required".to_string(),
            ));
        }

        validate_item_name_length(&request.item_name)?;

        // Validate amount
        if request.amount < 0 || request.amount > 999_999_999 {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rate
        if request.tax_rate < 0 || request.tax_rate > 100 {
            return Err(TransactionError::ValidationError(
                "Tax rate must be between 0 and 100".to_string(),
            ));
        }

        // Validate tax amount
        if request.tax_amount < 0 {
            return Err(TransactionError::ValidationError(
                "Tax amount cannot be negative".to_string(),
            ));
        }

        // The linked product must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::PRODUCT_EXISTS_FOR_USER, user_id, request.product_id).await? {
            return Err(TransactionError::ValidationError("Product not found".to_string()));
        }

        // Everything below — the memo resolution / in-place update, the
        // detail update and the old memo's cleanup — runs in one transaction.
        // The memo used to be updated on the pool first, so a detail update
        // that then failed (FK error, concurrent delete) left the memo text
        // changed anyway (latent-audit L3).
        let mut tx = self.pool.begin().await?;

        // Get existing detail to check memo_id
        let existing: Option<TransactionDetail> = sqlx::query_as(
            sql_queries::TRANSACTION_DETAIL_GET_BY_ID
        )
        .bind(detail_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;

        let existing_detail = existing.ok_or(TransactionError::NotFound)?;

        let header_category1: String =
            sqlx::query_scalar(sql_queries::TRANSACTION_HEADER_CATEGORY1_FOR_USER)
                .bind(existing_detail.transaction_id)
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await?
                .ok_or(TransactionError::NotFound)?;
        ensure_detail_category1_matches(&request.category1_code, &header_category1)?;

        // Handle memo update. The old code mutated / deleted the referenced
        // memo row directly, which corrupts any header or sibling detail that
        // shared the same MEMO_ID via MEMO_FIND_BY_TEXT reuse. Gate every
        // destructive step on a share check.
        //
        // Note: `deferred_memo_delete` carries the old MEMO_ID out to *after*
        // the DETAIL update. Deleting a memo row while the detail still
        // references it violates the MEMOS FK under production settings
        // (PRAGMA foreign_keys = ON), so the delete must run only once the
        // reference has been released.
        let (memo_id, deferred_memo_delete) = if let Some(text) = &request.memo {
            // Stored trimmed, like every other memo write: MEMO_FIND_BY_TEXT
            // dedups on the trimmed text, so an untrimmed in-place update
            // could create duplicate memo rows (latent-audit L3).
            let text = text.trim();
            if !text.is_empty() {
                validate_memo_length(text)?;

                let resolved = if let Some(old_memo_id) = existing_detail.memo_id {
                    let shared = Self::memo_usage_count_on(&mut *tx, old_memo_id).await? > 1;
                    if shared {
                        // Old memo has other references — must not mutate it.
                        // Point this detail at a fresh/reused memo instead.
                        Self::get_or_create_memo_id_in_tx(&mut tx, user_id, Some(text)).await?
                    } else {
                        // Only this detail uses the old memo — safe in place.
                        sqlx::query(sql_queries::MEMO_UPDATE)
                            .bind(text)
                            .bind(old_memo_id)
                            .execute(&mut *tx)
                            .await?;
                        Some(old_memo_id)
                    }
                } else {
                    // No prior memo — find-or-create to avoid duplicate rows
                    // when the same text already lives in MEMOS.
                    Self::get_or_create_memo_id_in_tx(&mut tx, user_id, Some(text)).await?
                };
                (resolved, None)
            } else {
                // Text cleared — defer the old memo's cleanup until after
                // the DETAIL update has released its reference.
                (None, existing_detail.memo_id)
            }
        } else {
            (existing_detail.memo_id, None)
        };

        // Update detail
        let result = sqlx::query(sql_queries::TRANSACTION_DETAIL_UPDATE_FULL)
            .bind(&request.category1_code)
            .bind(&request.category2_code)
            .bind(&request.category3_code)
            .bind(&request.item_name)
            .bind(request.amount)
            .bind(request.tax_amount)
            .bind(request.tax_rate)
            .bind(request.amount_including_tax)
            .bind(request.product_id)
            .bind(memo_id)
            .bind(detail_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        // Now that the detail's MEMO_ID has been released (or overwritten),
        // clean up the old memo row if the user cleared the memo text and
        // nothing else still points at it.
        if let Some(old_memo_id) = deferred_memo_delete {
            if Self::memo_usage_count_on(&mut *tx, old_memo_id).await? == 0 {
                sqlx::query(sql_queries::MEMO_DELETE)
                    .bind(old_memo_id)
                    .execute(&mut *tx)
                    .await?;
            }
        }

        tx.commit().await?;

        Ok(())
    }

    /// Delete a transaction detail
    pub async fn delete_transaction_detail(
        &self,
        user_id: i64,
        detail_id: i64,
    ) -> Result<(), TransactionError> {
        // Get detail to check if it exists and get memo_id
        let detail: Option<TransactionDetail> = sqlx::query_as(
            sql_queries::TRANSACTION_DETAIL_GET_BY_ID
        )
        .bind(detail_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        let detail = detail.ok_or(TransactionError::NotFound)?;

        // Save memo_id for later deletion
        let memo_id = detail.memo_id;

        // Delete detail first (to release foreign key constraint)
        let result = sqlx::query(sql_queries::TRANSACTION_DETAIL_DELETE_BY_ID)
            .bind(detail_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        // Delete memo only when the detail we just removed held the last
        // reference. Header rows and sibling details can also point at this
        // MEMO_ID (via MEMO_FIND_BY_TEXT reuse); dropping it unconditionally
        // would leave those references dangling.
        if let Some(memo_id) = memo_id {
            if self.memo_usage_count(memo_id).await? == 0 {
                sqlx::query(sql_queries::MEMO_DELETE)
                    .bind(memo_id)
                    .execute(&self.pool)
                    .await?;
            }
        }

        Ok(())
    }

    /// Compute what `TOTAL_AMOUNT` should be for a transaction header given
    /// its current details and saved `TAX_ROUNDING_TYPE` / `TAX_INCLUDED_TYPE`. The frontend calls
    /// this after a detail edit to find out whether the header total it has
    /// cached is still correct, and prompts the user before overwriting it.
    ///
    /// Returns `None` when the header has no details: there is nothing to
    /// recommend, and a `0` would prompt the user to wipe a total entered
    /// directly on the header (latent-audit H4).
    pub async fn compute_recommended_total(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<Option<i64>, TransactionError> {
        let header_row = sqlx::query(sql_queries::TRANSACTION_HEADER_GET_TAX_SETTINGS)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(TransactionError::NotFound)?;
        let rounding_type: i64 = header_row.get("TAX_ROUNDING_TYPE");
        let included_type: i64 = header_row.get("TAX_INCLUDED_TYPE");

        // A cancelled expense and its refund keep their total (the refund is
        // the whole amount), so there is no other total to offer.
        if self.find_cancellation(user_id, transaction_id).await?.is_some() {
            return Ok(None);
        }

        let detail_rows = sqlx::query(sql_queries::TRANSACTION_DETAIL_GET_FOR_RECALC)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let details: Vec<DetailForRecalc> = detail_rows
            .iter()
            .map(|r| DetailForRecalc {
                amount: r.get("AMOUNT"),
                amount_including_tax: r.get("AMOUNT_INCLUDING_TAX"),
                tax_rate: r.get("TAX_RATE"),
            })
            .collect();

        if details.is_empty() {
            return Ok(None);
        }

        Ok(Some(calculate_recommended_total_with_settings(
            &details,
            rounding_type,
            included_type,
        )))
    }

    /// Recompute every transaction header's `TOTAL_AMOUNT` for `user_id`
    /// from the current details, and persist the result. Wraps the whole
    /// pass in a single SQL transaction so a failure mid-flight rolls back
    /// every change. A timestamped copy of the DB file is taken first
    /// (after a WAL checkpoint) so the user can roll the data back even
    /// after the transaction commits — see `restore_totals_from_backup`.
    pub async fn recalculate_all_transaction_totals(
        &self,
        user_id: i64,
    ) -> Result<RecalcSummary, TransactionError> {
        // Force the WAL log into the main DB file before we copy it; otherwise
        // the backup would miss any writes that have not been checkpointed yet.
        sqlx::query("PRAGMA wal_checkpoint(FULL)")
            .execute(&self.pool)
            .await?;

        // Build a timestamped backup path next to the live DB and copy.
        let main_path = crate::db::get_db_path();
        let dir = main_path.parent().ok_or_else(|| {
            TransactionError::DatabaseError("DB path has no parent directory".to_string())
        })?;
        // Each run gets its own backup (and therefore its own change
        // journal): millisecond precision plus a numeric suffix when a file
        // with that name already exists. Two runs in the same second used to
        // share one path, so the second overwrote the first run's backup and
        // journal and the first rollback restored nothing (CodeRabbit on
        // #147).
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S_%3f");
        let base_name = format!("KakeiBonDB.sqlite3.backup_before_recalc_{}", timestamp);
        let mut backup_path = dir.join(&base_name);
        let mut suffix = 2;
        while backup_path.exists() || recalc_journal_path(&backup_path).exists() {
            backup_path = dir.join(format!("{}_{}", base_name, suffix));
            suffix += 1;
        }
        std::fs::copy(&main_path, &backup_path).map_err(|e| {
            TransactionError::DatabaseError(format!(
                "Failed to copy DB to backup path {:?}: {}",
                backup_path, e
            ))
        })?;

        let mut tx = self.pool.begin().await?;

        // Load every header for this user up front. Holding them in memory
        // keeps the hot loop below from interleaving SELECT cursors with
        // UPDATE statements on the same transaction.
        let header_rows = sqlx::query(
            "SELECT TRANSACTION_ID, TRANSACTION_DATE, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, TOTAL_AMOUNT \
             FROM TRANSACTIONS_HEADER WHERE USER_ID = ? \
             ORDER BY TRANSACTION_DATE, TRANSACTION_ID",
        )
        .bind(user_id)
        .fetch_all(&mut *tx)
        .await?;

        // PR12 (Fable-5 #32): fetch every detail row for the user in
        // one query and bucket by TRANSACTION_ID before the loop below,
        // instead of running one SELECT per header. On a database with
        // 1000 headers this collapses 1001 queries to 2. The SQL's
        // `ORDER BY TRANSACTION_ID, DETAIL_ID` preserves the in-detail
        // ordering the single-transaction query used to give us, so
        // `detail_amounts` and the tax-recompute inputs are identical.
        let all_detail_rows =
            sqlx::query(sql_queries::TRANSACTION_DETAIL_GET_ALL_FOR_USER_RECALC)
                .bind(user_id)
                .fetch_all(&mut *tx)
                .await?;
        let mut details_by_txn: std::collections::HashMap<i64, Vec<DetailForRecalc>> =
            std::collections::HashMap::new();
        for row in all_detail_rows {
            let txn_id: i64 = row.get("TRANSACTION_ID");
            details_by_txn.entry(txn_id).or_default().push(DetailForRecalc {
                amount: row.get("AMOUNT"),
                amount_including_tax: row.get("AMOUNT_INCLUDING_TAX"),
                tax_rate: row.get("TAX_RATE"),
            });
        }

        // A cancelled pair keeps equal totals on both sides, so the recalc
        // leaves both of its headers as they are.
        let cancelled_ids: std::collections::HashSet<i64> =
            sqlx::query_scalar(sql_queries::TRANSACTION_CANCELLATION_IDS_FOR_USER)
                .bind(user_id)
                .bind(user_id)
                .fetch_all(&mut *tx)
                .await?
                .into_iter()
                .collect();

        let total_headers = header_rows.len() as i64;
        let mut settings_corrected = 0i64;
        let mut total_overwritten = 0i64;
        let mut skipped = 0i64;
        let mut changes: Vec<RecalcChangeEntry> = Vec::new();
        let mut journal: Vec<RecalcJournalEntry> = Vec::new();

        for header_row in header_rows {
            let txn_id: i64 = header_row.get("TRANSACTION_ID");
            let txn_date: String = header_row.get("TRANSACTION_DATE");
            let rounding_before: i64 = header_row.get("TAX_ROUNDING_TYPE");
            let included_before: i64 = header_row.get("TAX_INCLUDED_TYPE");
            let total_before: i64 = header_row.get("TOTAL_AMOUNT");

            // Take the pre-loaded details for this header (removing to
            // release memory as we go); a header with no detail rows
            // yields an empty Vec, matching the prior fetch behaviour.
            let details = details_by_txn.remove(&txn_id).unwrap_or_default();

            if cancelled_ids.contains(&txn_id) {
                skipped += 1;
                continue;
            }

            // A header without details (e.g. a salary entered as a bare
            // total) has nothing to recompute from: every pattern yields 0,
            // which would overwrite the user's TOTAL_AMOUNT with 0
            // (latent-audit H4). Leave it untouched.
            if details.is_empty() {
                skipped += 1;
                continue;
            }
            let detail_amounts: Vec<i64> = details.iter().map(|d| d.amount).collect();

            // First, prefer to keep the user-entered TOTAL_AMOUNT verbatim by
            // searching for a (rounding, included) pattern that reproduces it.
            // If we find one, the only correction we need to make is to the
            // header's tax setting columns. If we do not, we fall back to
            // overwriting TOTAL_AMOUNT with what the *existing* settings
            // produce, since the user's entry is then internally inconsistent
            // with the details and we have no signal to prefer it.
            match find_matching_pattern(
                &details,
                total_before,
                (rounding_before, included_before),
            ) {
                Some((rounding_after, included_after))
                    if rounding_after == rounding_before
                        && included_after == included_before =>
                {
                    skipped += 1;
                }
                Some((rounding_after, included_after)) => {
                    sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE_TAX_SETTINGS_ONLY)
                        .bind(rounding_after)
                        .bind(included_after)
                        .bind(txn_id)
                        .bind(user_id)
                        .execute(&mut *tx)
                        .await?;
                    settings_corrected += 1;
                    changes.push(RecalcChangeEntry {
                        transaction_date: txn_date.clone(),
                        detail_amounts: detail_amounts.clone(),
                        total_amount_before: total_before,
                        total_amount_after: total_before,
                        tax_rounding_type_before: rounding_before,
                        tax_rounding_type_after: rounding_after,
                        tax_included_type_before: included_before,
                        tax_included_type_after: included_after,
                        change_type: "settings_corrected".to_string(),
                    });
                    journal.push(RecalcJournalEntry {
                        transaction_id: txn_id,
                        before: RecalcHeaderState {
                            total_amount: total_before,
                            tax_rounding_type: rounding_before,
                            tax_included_type: included_before,
                        },
                        after: RecalcHeaderState {
                            total_amount: total_before,
                            tax_rounding_type: rounding_after,
                            tax_included_type: included_after,
                        },
                    });
                }
                None => {
                    let total_after = calculate_recommended_total_with_settings(
                        &details,
                        rounding_before,
                        included_before,
                    );
                    if total_after == total_before {
                        // No pattern matched and the existing settings still
                        // happen to land on the existing total. Nothing to do.
                        skipped += 1;
                    } else {
                        sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE_TOTAL_ONLY)
                            .bind(total_after)
                            .bind(txn_id)
                            .bind(user_id)
                            .execute(&mut *tx)
                            .await?;
                        total_overwritten += 1;
                        changes.push(RecalcChangeEntry {
                            transaction_date: txn_date.clone(),
                            detail_amounts: detail_amounts.clone(),
                            total_amount_before: total_before,
                            total_amount_after: total_after,
                            tax_rounding_type_before: rounding_before,
                            tax_rounding_type_after: rounding_before,
                            tax_included_type_before: included_before,
                            tax_included_type_after: included_before,
                            change_type: "total_overwritten".to_string(),
                        });
                        journal.push(RecalcJournalEntry {
                            transaction_id: txn_id,
                            before: RecalcHeaderState {
                                total_amount: total_before,
                                tax_rounding_type: rounding_before,
                                tax_included_type: included_before,
                            },
                            after: RecalcHeaderState {
                                total_amount: total_after,
                                tax_rounding_type: rounding_before,
                                tax_included_type: included_before,
                            },
                        });
                    }
                }
            }
        }

        // Write the change journal before committing: if the commit then
        // fails, the journal is stale but harmless (restore only reverts
        // rows that still hold the journaled "after" state).
        let journal = RecalcJournal { user_id, changes: journal };
        let journal_json = serde_json::to_string(&journal).map_err(|e| {
            TransactionError::DatabaseError(format!("Failed to serialize recalc journal: {}", e))
        })?;
        std::fs::write(recalc_journal_path(&backup_path), journal_json).map_err(|e| {
            TransactionError::DatabaseError(format!("Failed to write recalc journal: {}", e))
        })?;

        tx.commit().await?;

        Ok(RecalcSummary {
            total_headers,
            settings_corrected,
            total_overwritten,
            skipped,
            backup_path: backup_path.to_string_lossy().to_string(),
            changes,
        })
    }

    /// Roll back a `recalculate_all_transaction_totals` run, using the change
    /// journal written next to its backup (`<backup>.changes.json`).
    ///
    /// Only the headers the recalc changed are touched, and for each of them
    /// the three columns it may have changed (`TOTAL_AMOUNT`,
    /// `TAX_ROUNDING_TYPE`, `TAX_INCLUDED_TYPE`) are reverted together — and
    /// only while the row still holds exactly what the recalc wrote, so a
    /// rollback never erases an edit made after the recalculation ran
    /// (latent-audit M9). The backup DB file itself stays untouched as a
    /// full copy for manual recovery.
    pub async fn restore_totals_from_backup(
        &self,
        user_id: i64,
        backup_path: &str,
    ) -> Result<RestoreSummary, TransactionError> {
        let backup = std::path::Path::new(backup_path);
        if !backup.exists() {
            return Err(TransactionError::ValidationError(format!(
                "Backup file does not exist: {}",
                backup_path
            )));
        }
        // Only allow paths that live in the same directory as the live DB.
        // Stops a hostile caller from passing an arbitrary file path that
        // ATTACH would happily open.
        let main_dir = crate::db::get_db_path()
            .parent()
            .map(|p| p.to_path_buf())
            .ok_or_else(|| {
                TransactionError::DatabaseError("DB path has no parent directory".to_string())
            })?;
        // Canonicalize both sides so `..` segments and symlinks cannot be used
        // to point ATTACH at a file outside the DB directory.
        let main_dir = main_dir.canonicalize().unwrap_or(main_dir);
        let backup_dir = backup
            .parent()
            .map(|p| p.canonicalize().unwrap_or_else(|_| p.to_path_buf()))
            .ok_or_else(|| {
                TransactionError::ValidationError(
                    "Backup path has no parent directory".to_string(),
                )
            })?;
        if backup_dir != main_dir {
            return Err(TransactionError::ValidationError(format!(
                "Backup must live in the kakeibon DB directory ({:?})",
                main_dir
            )));
        }

        let journal_path = recalc_journal_path(backup);
        let journal_json = std::fs::read_to_string(&journal_path).map_err(|_| {
            TransactionError::ValidationError(format!(
                "Recalc change journal not found for backup: {}",
                backup_path
            ))
        })?;
        let journal: RecalcJournal = serde_json::from_str(&journal_json).map_err(|e| {
            TransactionError::ValidationError(format!("Invalid recalc change journal: {}", e))
        })?;
        if journal.user_id != user_id {
            return Err(TransactionError::ValidationError(
                "Backup belongs to a different user".to_string(),
            ));
        }

        // Revert only the headers the recalc changed, all three columns, and
        // only while each still holds exactly what the recalc wrote. A header
        // edited after the recalc keeps the user's edit (latent-audit M9).
        let mut tx = self.pool.begin().await?;
        let mut restored = 0i64;
        for entry in &journal.changes {
            let result = sqlx::query(sql_queries::TRANSACTION_HEADER_REVERT_RECALC)
                .bind(entry.before.total_amount)
                .bind(entry.before.tax_rounding_type)
                .bind(entry.before.tax_included_type)
                .bind(entry.transaction_id)
                .bind(user_id)
                .bind(entry.after.total_amount)
                .bind(entry.after.tax_rounding_type)
                .bind(entry.after.tax_included_type)
                .execute(&mut *tx)
                .await?;
            restored += result.rows_affected() as i64;
        }
        tx.commit().await?;

        Ok(RestoreSummary { restored })
    }

    /// Set `TOTAL_AMOUNT` on a transaction header without touching any other
    /// field. The frontend reaches for this after the user confirms the
    /// "header total drifted from details" prompt.
    pub async fn update_transaction_header_total(
        &self,
        user_id: i64,
        transaction_id: i64,
        new_total: i64,
    ) -> Result<(), TransactionError> {
        if new_total < 0 || new_total > 999_999_999 {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // The total of a cancelled pair stays equal on both sides.
        if self.find_cancellation(user_id, transaction_id).await?.is_some() {
            let current = self.get_transaction_header(user_id, transaction_id).await?;
            if current.total_amount != new_total {
                return Err(TransactionError::CancellationLocked);
            }
        }

        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE_TOTAL_ONLY)
            .bind(new_total)
            .bind(transaction_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        Ok(())
    }
}

#[cfg(test)]
#[path = "unit_tests/transaction.rs"]
mod tests;


#[cfg(test)]
#[path = "latent_audit/transaction.rs"]
mod latent_audit;

use sqlx::{SqlitePool, Row};
use serde::{Serialize, Deserialize};
use crate::api_error::ApiError;
use crate::{sql_queries, consts, validation};
use crate::consts::TRANSACTION_ENTITY_LABEL;
use crate::services::like_escape::escape_like_pattern;
pub use crate::types::transaction::{TransactionHeader, SaveTransactionRequest, TransactionDetail, SaveTransactionDetailRequest, TransactionDetailWithInfo, TransactionHeaderWithInfo, Transaction, TransactionListResponse, TransactionError, RecalculationSummary, RecalculationChangeEntry, RestoreSummary, DetailForRecalculation, AccountPairError};


/// Transaction service for managing income/expense data
pub struct TransactionService {
    pool: SqlitePool,
    /// The file behind `pool`. The bulk total recalculation backs it up
    /// next to itself, and a restore only accepts backups from there.
    database_path: std::path::PathBuf,
}

impl std::fmt::Display for TransactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionError::DatabaseError(message) => write!(f, "Database error: {}", message),
            TransactionError::ValidationError(message) => write!(f, "Validation error: {}", message),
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
///   - `ValidationError(message)`  → `validation` (message preserved so the
///                               screens can still dispatch bounded-field
///                               errors — `"Item name must be …"`,
///                               `"Memo must be …"` — to the right inline
///                               input via `startsWith`)
///   - `DatabaseError(message)`    → `database`
impl From<TransactionError> for ApiError {
    fn from(err: TransactionError) -> Self {
        match err {
            TransactionError::NotFound => ApiError::not_found(TRANSACTION_ENTITY_LABEL),
            TransactionError::ValidationError(message) => ApiError::validation(message),
            TransactionError::DatabaseError(message) => ApiError::database(message),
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

/// Account checks shared by transaction and recurring rule writes.
///
/// TRANSFER with the same FROM and TO account is meaningless (net movement
/// is zero). The dashboard-side `ACCOUNT_BALANCES_AS_OF` CASE evaluates the
/// +TO arm before the -FROM arm and stops at first match, so such a row was
/// counted as a one-sided credit and inflated the account balance by the
/// transfer amount (Fable-5 review #20). The CASE was made symmetric too, as
/// a second line of defence for legacy rows.
pub(crate) fn check_account_pair(
    category1_code: &str,
    from_account_code: &str,
    to_account_code: &str,
) -> Result<(), AccountPairError> {
    if missing_required_account(category1_code, from_account_code, to_account_code) {
        return Err(AccountPairError::AccountRequired);
    }
    if category1_code == "TRANSFER" && from_account_code == to_account_code {
        return Err(AccountPairError::TransferSameAccount);
    }
    Ok(())
}

impl From<AccountPairError> for TransactionError {
    fn from(err: AccountPairError) -> Self {
        match err {
            AccountPairError::AccountRequired => TransactionError::AccountRequired,
            AccountPairError::TransferSameAccount => TransactionError::TransferSameAccount,
        }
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

/// The header columns a bulk recalculation may change, as one comparable tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct RecalculationHeaderState {
    total_amount: i64,
    tax_rounding_type: i64,
    tax_included_type: i64,
}

/// One header the recalculation changed: the state it found and the state it wrote.
#[derive(Debug, Serialize, Deserialize)]
struct RecalculationJournalEntry {
    transaction_id: i64,
    before: RecalculationHeaderState,
    after: RecalculationHeaderState,
}

/// Change journal written next to the recalculation backup
/// (`<backup>.changes.json`). `restore_totals_from_backup` replays it in
/// reverse: only the headers the recalculation actually changed are reverted — all
/// three columns — and only while they still hold the value the recalculation
/// wrote, so edits made after the recalculation survive (latent-audit M9).
#[derive(Debug, Serialize, Deserialize)]
struct RecalculationJournal {
    user_id: i64,
    changes: Vec<RecalculationJournalEntry>,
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
fn detail_included_amount(detail: &DetailForRecalculation, tax_rounding_type: i64) -> i64 {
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
    details: &[DetailForRecalculation],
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
    details: &[DetailForRecalculation],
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
/// fits, in which case the bulk-recalculation flow falls back to overwriting the
/// total with whatever the existing settings produce.
///
/// The caller-supplied `preferred` pair (the header's currently-stored
/// `(rounding, included)`) is always tried first: whenever the existing
/// settings already reproduce `target_total` — a very common case for
/// receipts whose total has no fractional part to round — the function
/// returns them verbatim so the bulk-recalculation flow can skip the header
/// instead of silently rewriting the tax setting columns.
///
/// Fable-5 review #2 — without the preferred-first check, a header
/// saved as `HALF_UP + EXCLUDED` with a round-cent detail (e.g. 500円
/// at 10 % = 550円 exactly) matched the first PATTERNS entry, which is
/// `FLOOR + EXCLUDED`, and every bulk recalculation silently downgraded the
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
    details: &[DetailForRecalculation],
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

    for (rounding, included) in consts::TAX_SETTING_CANDIDATES {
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
    /// A service whose database is the single file of older versions.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool, database_path: crate::db::get_db_path() }
    }

    /// A service on the database stored at `database_path` (a user's own
    /// encrypted database).
    pub fn with_database_path(pool: SqlitePool, database_path: std::path::PathBuf) -> Self {
        Self { pool, database_path }
    }
}

mod header;
mod list;
mod memo;
pub(crate) use memo::find_or_insert_memo_in_tx;
mod detail;
mod totals;

#[cfg(test)]
#[path = "unit_tests/transaction.rs"]
mod tests;


#[cfg(test)]
#[path = "latent_audit/transaction.rs"]
mod latent_audit;

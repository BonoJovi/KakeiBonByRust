//! Enums and data structs of `services/transaction.rs`.

use serde::{Deserialize, Serialize};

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

/// Result of `recalculate_all_transaction_totals`. The frontend uses this to
/// tell the user how much work was actually done and where the safety-net
/// backup ended up, so they can roll back later from a single button click.
#[derive(Debug, Serialize, Deserialize)]
pub struct RecalculationSummary {
    /// Number of headers the recalculation walked.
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
    pub changes: Vec<RecalculationChangeEntry>,
}

/// One row of the change log returned by `recalculate_all_transaction_totals`.
///
/// `TRANSACTION_ID` is intentionally absent: it does not appear anywhere in
/// the regular UI, so identifying a row by `(TRANSACTION_DATE, TOTAL_AMOUNT)`
/// — with the per-detail amounts as a tiebreaker when those collide — is
/// what the user can actually map back to a transaction they recognise.
#[derive(Debug, Serialize, Deserialize)]
pub struct RecalculationChangeEntry {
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
pub struct DetailForRecalculation {
    pub amount: i64,
    pub amount_including_tax: Option<i64>,
    pub tax_rate: i64,
}

/// Why a write's account pair is refused; see
/// `services::transaction::check_account_pair`. Shared by transactions and
/// recurring rules, which map it to their own error variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountPairError {
    /// The account the category needs is the NONE account.
    AccountRequired,
    /// A TRANSFER from an account to the same account.
    TransferSameAccount,
}

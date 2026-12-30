use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, FromRow};
use crate::api_error::ApiError;
use crate::consts;
use crate::services::master_data;
use crate::sql_queries;
use crate::validation;

const CODE_LABEL: &str = "Account code";
const NAME_LABEL: &str = "Account name";
const ENTITY_LABEL: &str = "Account";
// The per-user "unspecified" account must never be deleted, disabled or
// edited: transactions and recurring rules point at it.
use consts::NONE_ACCOUNT_CODE;

fn reject_none_account(account_code: &str) -> Result<(), ApiError> {
    if account_code == NONE_ACCOUNT_CODE {
        return Err(ApiError::validation("The unspecified account cannot be changed"));
    }
    Ok(())
}

/// Normalize account code to uppercase
fn normalize_account_code(code: &str) -> String {
    code.trim().to_uppercase()
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct AccountTemplate {
    pub template_id: i64,
    pub template_code: String,
    pub template_name_ja: String,
    pub template_name_en: String,
    pub display_order: i64,
    pub entry_dt: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Account {
    pub account_id: i64,
    pub user_id: i64,
    pub account_code: String,
    pub account_name: String,
    pub template_code: String,
    pub initial_balance: i64,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}

/// Result row for `get_account_balances_as_of`. One row per active account,
/// representing the running balance after every actualised transaction up to
/// and including the given as-of date. Used by the dashboard so the user can
/// reconcile the chart totals against per-account ledgers.
#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct AccountBalance {
    pub account_code: String,
    pub account_name: String,
    pub balance: i64,
    pub display_order: i64,
    pub is_disabled: i64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AddAccountRequest {
    pub account_code: String,
    pub account_name: String,
    pub template_code: String,
    pub initial_balance: i64,
    pub is_disabled: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAccountRequest {
    pub account_code: String,
    pub account_name: String,
    pub template_code: String,
    pub initial_balance: i64,
    pub display_order: i64,
    pub is_disabled: i64,
}

/// Get all account templates
pub async fn get_account_templates(pool: &SqlitePool) -> Result<Vec<AccountTemplate>, ApiError> {
    let templates = sqlx::query_as::<_, AccountTemplate>(sql_queries::ACCOUNT_TEMPLATE_LIST)
        .fetch_all(pool)
        .await?;

    Ok(templates)
}

/// Get a user's accounts; disabled accounts only when `include_disabled`.
/// Every user, the admin included, sees only their own accounts
/// (latent-audit M4).
pub async fn get_accounts(
    pool: &SqlitePool,
    user_id: i64,
    include_disabled: bool,
) -> Result<Vec<Account>, ApiError> {
    let query = if include_disabled {
        sql_queries::ACCOUNT_LIST_BY_USER_INCLUDING_DISABLED
    } else {
        sql_queries::ACCOUNT_LIST_BY_USER
    };
    let accounts = sqlx::query_as::<_, Account>(query)
        .bind(user_id)
        .fetch_all(pool)
        .await?;

    Ok(accounts)
}

/// Compute the running balance of every active account for `user_id`,
/// counted up to and including `as_of_date` (`YYYY-MM-DD`). Each balance
/// starts from the account's `INITIAL_BALANCE` and applies actualised
/// transactions only (`IS_SCHEDULED = 0`):
///
///   + INCOME  with TO_ACCOUNT  matching the account
///   - EXPENSE with FROM_ACCOUNT matching the account
///   + TRANSFER with TO_ACCOUNT  matching the account
///   - TRANSFER with FROM_ACCOUNT matching the account
///
/// The single-pass CASE keeps each transaction visible to both the source
/// and destination accounts of a TRANSFER, with the sign flipped per side.
/// A disabled account is listed only while its balance is not zero, so money
/// left in a closed account stays visible (latent-audit M7).
pub async fn get_account_balances_as_of(
    pool: &SqlitePool,
    user_id: i64,
    as_of_date: &str,
) -> Result<Vec<AccountBalance>, ApiError> {
    let balances = sqlx::query_as::<_, AccountBalance>(sql_queries::ACCOUNT_BALANCES_AS_OF)
        .bind(as_of_date)
        .bind(user_id)
        .fetch_all(pool)
        .await?;

    Ok(balances)
}

/// Get a single account by code. Kept for module tests only after the
/// PR3/PR4 Fable-5 #26 refactor removed the delete/update pre-checks;
/// still useful as a post-write "did the row actually land" probe.
#[allow(dead_code)]
pub async fn get_account_by_code(
    pool: &SqlitePool,
    user_id: i64,
    account_code: &str,
) -> Result<Option<Account>, ApiError> {
    let account = sqlx::query_as::<_, Account>(sql_queries::ACCOUNT_GET_BY_CODE)
        .bind(user_id)
        .bind(account_code)
        .fetch_optional(pool)
        .await?;

    Ok(account)
}

/// Check if account code already exists
async fn check_duplicate_code(
    pool: &SqlitePool,
    user_id: i64,
    account_code: &str,
) -> Result<bool, ApiError> {
    master_data::value_exists(
        pool,
        sql_queries::ACCOUNT_CHECK_DUPLICATE_CODE,
        user_id,
        account_code,
    )
    .await
}

/// Add a new account, or reuse a disabled account with the same code
pub async fn add_account(
    pool: &SqlitePool,
    user_id: i64,
    mut request: AddAccountRequest,
) -> Result<String, ApiError> {
    // Normalize account code to uppercase
    request.account_code = normalize_account_code(&request.account_code);

    // Validate account code
    if request.account_code.is_empty() {
        return Err(ApiError::validation("Account code cannot be empty"));
    }
    // Checked on add only: the code cannot be changed after it is saved,
    // and update_account uses it just to find the row, so a code saved
    // before this limit existed stays editable.
    validation::validate_max_chars(CODE_LABEL, &request.account_code, consts::MAX_ACCOUNT_CODE_LEN)
        .map_err(ApiError::validation)?;
    reject_none_account(&request.account_code)?;
    let is_disabled = request.is_disabled.unwrap_or(0);
    master_data::validate_is_disabled(is_disabled)?;

    // `validate_master_name` bundles the non-empty and max-length checks that
    // shop/manufacturer/product go through. Using the same helper (rather than
    // the bare `validate_max_chars`) closes a gap where a request coming in
    // through a direct `invoke` — bypassing the frontend guard at
    // account-management.js:286-288 — could persist an all-whitespace name.
    validation::validate_master_name(NAME_LABEL, &request.account_name)
        .map_err(ApiError::validation)?;

    // Check for duplicate code (only active accounts)
    if check_duplicate_code(pool, user_id, &request.account_code).await? {
        return Err(ApiError::duplicate_code(ENTITY_LABEL));
    }

    // Get next display order
    let display_order = master_data::fetch_next_display_order(
        pool,
        sql_queries::ACCOUNT_GET_NEXT_DISPLAY_ORDER,
        user_id,
    )
    .await?;

    // Upsert account (insert, or reuse a disabled account with the same code)
    sqlx::query(sql_queries::ACCOUNT_UPSERT)
        .bind(user_id)
        .bind(&request.account_code)
        .bind(&request.account_name)
        .bind(&request.template_code)
        .bind(request.initial_balance)
        .bind(display_order)
        .bind(is_disabled)
        .execute(pool)
        .await?;

    Ok("Account added successfully".to_string())
}

/// Update an account
pub async fn update_account(
    pool: &SqlitePool,
    user_id: i64,
    mut request: UpdateAccountRequest,
) -> Result<String, ApiError> {
    // Normalize account code to uppercase
    request.account_code = normalize_account_code(&request.account_code);
    reject_none_account(&request.account_code)?;

    // `validate_master_name` bundles the non-empty and max-length checks that
    // shop/manufacturer/product go through. Using the same helper (rather than
    // the bare `validate_max_chars`) closes a gap where a request coming in
    // through a direct `invoke` — bypassing the frontend guard at
    // account-management.js:286-288 — could persist an all-whitespace name.
    validation::validate_master_name(NAME_LABEL, &request.account_name)
        .map_err(ApiError::validation)?;
    master_data::validate_is_disabled(request.is_disabled)?;

    // Pre-check `get_account_by_code().ok_or(NotFound)?` was removed here
    // (Fable-5 review #26): rows_affected from the UPDATE tells us the
    // same thing in one round-trip instead of two, and it closes the
    // TOCTOU window where the row could vanish between the pre-check
    // and the update. shop/manufacturer/product got the same treatment
    // in PR3 via master_data::ensure_update_affected_one.
    let affected = sqlx::query(sql_queries::ACCOUNT_UPDATE)
        .bind(&request.account_name)
        .bind(&request.template_code)
        .bind(request.initial_balance)
        .bind(request.display_order)
        .bind(request.is_disabled)
        .bind(user_id)
        .bind(&request.account_code)
        .execute(pool)
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found(ENTITY_LABEL));
    }

    Ok("Account updated successfully".to_string())
}

/// Delete an account. Rejected with `ApiError::in_use("Account")` when any
/// transaction or recurring rule still names this account on either side
/// (FROM/TO) — see `sql_queries::ACCOUNT_CHECK_IN_USE` — and otherwise the
/// row is removed; an account still in use is retired by disabling it
/// (latent-audit M7). Kept off the shared `MasterCrudSpec` path because the
/// account handle is a String CODE, not an i64 id (Fable-5 #26 note in
/// `account.rs`).
pub async fn delete_account(
    pool: &SqlitePool,
    user_id: i64,
    account_code: &str,
) -> Result<String, ApiError> {
    // Normalize account code to uppercase
    let account_code = normalize_account_code(account_code);
    reject_none_account(&account_code)?;

    // Check and delete in one transaction, like the other masters
    // (latent-audit L21).
    let mut tx = pool.begin().await?;
    let (in_use,): (i64,) = sqlx::query_as(sql_queries::ACCOUNT_CHECK_IN_USE)
        .bind(user_id)
        .bind(&account_code)
        .bind(&account_code)
        .bind(user_id)
        .bind(&account_code)
        .bind(&account_code)
        .fetch_one(&mut *tx)
        .await?;
    master_data::reject_if_in_use(ENTITY_LABEL, in_use)?;

    // Same rows_affected treatment as delete_shop / delete_manufacturer /
    // delete_product (PR3, Fable-5 #26): 0 rows maps to NotFound instead of
    // a separate pre-check.
    let affected = sqlx::query(sql_queries::ACCOUNT_DELETE)
        .bind(user_id)
        .bind(&account_code)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found(ENTITY_LABEL));
    }
    tx.commit().await?;

    Ok("Account deleted successfully".to_string())
}

/// Initialize NONE account for a new user
/// This is required for irregular transactions that don't specify an account.
///
/// Standalone form of [`initialize_none_account_in_tx`]. Registration now
/// seeds inside its own transaction (latent-audit L26); this wrapper is kept
/// because the module tests exercise the NONE-account contract through it.
#[allow(dead_code)]
pub async fn initialize_none_account(pool: &SqlitePool, user_id: i64) -> Result<(), String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Failed to initialize NONE account: {}", e))?;
    initialize_none_account_in_tx(&mut tx, user_id).await?;
    tx.commit()
        .await
        .map_err(|e| format!("Failed to initialize NONE account: {}", e))
}

/// Create the user's NONE account inside the caller's transaction, so user
/// registration can create the user, its categories and this account
/// atomically (latent-audit L26). An existing active NONE account is left
/// alone (re-initialization is a no-op).
pub(crate) async fn initialize_none_account_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
) -> Result<(), String> {
    let none_template = sqlx::query_as::<_, AccountTemplate>(sql_queries::ACCOUNT_TEMPLATE_GET_NONE)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| format!("Failed to get NONE template: {}", e))?;

    let (existing,): (i64,) = sqlx::query_as(sql_queries::ACCOUNT_CHECK_DUPLICATE_CODE)
        .bind(user_id)
        .bind("NONE")
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| format!("Failed to initialize NONE account: {}", e))?;
    if existing > 0 {
        return Ok(());
    }

    let (display_order,): (i64,) = sqlx::query_as(sql_queries::ACCOUNT_GET_NEXT_DISPLAY_ORDER)
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| format!("Failed to initialize NONE account: {}", e))?;

    sqlx::query(sql_queries::ACCOUNT_UPSERT)
        .bind(user_id)
        .bind("NONE")
        .bind(&none_template.template_name_ja)
        .bind("NONE")
        .bind(0_i64)
        .bind(display_order)
        .bind(0_i64)
        .execute(&mut **tx)
        .await
        .map_err(|e| format!("Failed to initialize NONE account: {}", e))?;
    Ok(())
}

#[cfg(test)]
#[path = "unit_tests/account.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/account.rs"]
mod latent_audit;

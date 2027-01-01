use crate::AppState;
use crate::api_error;
use crate::services;
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn get_account_templates(
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::account::AccountTemplate>, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::account::get_account_templates(db.pool()).await
}

/// Compute the running balance of every active account for the current
/// session user, summed across all actualised transactions up to (and
/// including) `as_of_date`. Used by the dashboard's "Account Balances"
/// panel to give the user a number they can reconcile chart totals
/// against.
#[tauri::command]
pub async fn get_account_balances_as_of(
    as_of_date: String,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<services::account::AccountBalance>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::account::get_account_balances_as_of(db.pool(), user_id, &as_of_date).await
}

#[tauri::command]
pub async fn get_accounts(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::account::Account>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    // Everyone, the admin included, sees only their own accounts
    // (latent-audit M4).
    services::account::get_accounts(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
pub async fn add_account(
    account_code: String,
    account_name: String,
    template_code: String,
    initial_balance: i64,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::account::AddAccountRequest {
        account_code,
        account_name,
        template_code,
        initial_balance,
        is_disabled,
    };

    services::account::add_account(db.pool(), user_id, request).await
}

#[tauri::command]
pub async fn update_account(
    account_code: String,
    account_name: String,
    template_code: String,
    initial_balance: i64,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::account::UpdateAccountRequest {
        account_code,
        account_name,
        template_code,
        initial_balance,
        display_order,
        is_disabled,
    };

    services::account::update_account(db.pool(), user_id, request).await
}

#[tauri::command]
pub async fn delete_account(
    account_code: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    services::account::delete_account(db.pool(), user_id, &account_code).await
}

use crate::AppState;
use crate::api_error;
use crate::services;
use crate::consts::{LANG_DEFAULT};
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn get_transactions(
    start_date: Option<String>,
    end_date: Option<String>,
    category1_code: Option<String>,
    category2_code: Option<String>,
    category3_code: Option<String>,
    min_amount: Option<i64>,
    max_amount: Option<i64>,
    keyword: Option<String>,
    include_scheduled: Option<bool>,
    page: i64,
    per_page: i64,
    state: tauri::State<'_, AppState>
) -> Result<services::transaction::TransactionListResponse, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let lang = state.settings.lock().await.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    Ok(transaction.get_transactions(
        user_id,
        start_date.as_deref(),
        end_date.as_deref(),
        category1_code.as_deref(),
        category2_code.as_deref(),
        category3_code.as_deref(),
        min_amount,
        max_amount,
        keyword.as_deref(),
        include_scheduled.unwrap_or(false),
        page,
        per_page,
        &lang,
    )
    .await?)
}

#[tauri::command]
pub async fn delete_transaction(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    Ok(transaction.delete_transaction(user_id, transaction_id).await?)
}

/// Cancel an actual expense as a whole: the app creates the refund (an income
/// of the same total, into the account the expense was paid from, dated
/// `refund_date` "YYYY-MM-DD HH:MM:SS") and pairs the two, so both drop out
/// of every aggregation. Returns the refund's transaction id.
#[tauri::command]
pub async fn cancel_transaction(
    transaction_id: i64,
    refund_date: String,
    state: tauri::State<'_, AppState>
) -> Result<i64, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    Ok(transaction.cancel_transaction(user_id, transaction_id, &refund_date).await?)
}

#[tauri::command]
pub async fn save_transaction_header(
    shop_id: Option<i64>,
    category1_code: String,
    from_account_code: String,
    to_account_code: String,
    transaction_date: String,
    total_amount: i64,
    tax_rounding_type: i64,
    tax_included_type: i64,
    memo: Option<String>,
    is_scheduled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<i64, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;

    let request = services::transaction::SaveTransactionRequest {
        shop_id,
        category1_code,
        from_account_code,
        to_account_code,
        transaction_date,
        total_amount,
        tax_rounding_type,
        tax_included_type,
        memo,
        is_scheduled,
    };

    Ok(transaction.save_transaction_header(user_id, request).await?)
}

#[tauri::command]
pub async fn get_transaction_header(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    let (header, memo_text) = transaction.get_transaction_header_with_memo(user_id, transaction_id).await?;
    // Whether it is in a cancelled pair, for the edit window's note and lock.
    let info = transaction.get_transaction_header_with_info(user_id, transaction_id).await?;

    Ok(serde_json::json!({
        "transaction_id": header.transaction_id,
        "user_id": header.user_id,
        "shop_id": header.shop_id,
        "transaction_date": header.transaction_date,
        "category1_code": header.category1_code,
        "from_account_code": header.from_account_code,
        "to_account_code": header.to_account_code,
        "total_amount": header.total_amount,
        "tax_rounding_type": header.tax_rounding_type,
        "tax_included_type": header.tax_included_type,
        "memo_id": header.memo_id,
        "is_disabled": header.is_disabled,
        "is_scheduled": header.is_scheduled,
        "entry_dt": header.entry_dt,
        "update_dt": header.update_dt,
        "memo": memo_text,
        "cancel_role": info.cancel_role,
        "cancel_partner_date": info.cancel_partner_date
    }))
}

#[tauri::command]
pub async fn select_transaction_headers(
    transaction_ids: Vec<i64>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::transaction::TransactionHeader>, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    let mut headers = Vec::new();
    for transaction_id in transaction_ids {
        match transaction.get_transaction_header(user_id, transaction_id).await {
            Ok(header) => headers.push(header),
            // Ids the user no longer owns are skipped, but a database failure
            // must not be reported as an incomplete-but-successful selection.
            Err(services::transaction::TransactionError::NotFound) => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(headers)
}

#[tauri::command]
pub async fn update_transaction_header(
    transaction_id: i64,
    shop_id: Option<i64>,
    category1_code: String,
    from_account_code: String,
    to_account_code: String,
    transaction_date: String,
    total_amount: i64,
    tax_rounding_type: i64,
    tax_included_type: i64,
    memo: Option<String>,
    is_scheduled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    let request = services::transaction::SaveTransactionRequest {
        shop_id,
        category1_code,
        from_account_code,
        to_account_code,
        transaction_date,
        total_amount,
        tax_rounding_type,
        tax_included_type,
        memo,
        is_scheduled,
    };

    Ok(transaction.update_transaction_header(user_id, transaction_id, request).await?)
}

#[tauri::command]
pub async fn confirm_scheduled_transaction(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    Ok(transaction.confirm_scheduled_transaction(user_id, transaction_id).await?)
}

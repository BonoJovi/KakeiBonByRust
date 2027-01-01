use crate::AppState;
use crate::api_error;
use crate::services;
use crate::consts::{LANG_DEFAULT};
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn get_transaction_header_with_info(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<services::transaction::TransactionHeaderWithInfo, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction.get_transaction_header_with_info(user_id, transaction_id).await?)
}

#[tauri::command]
pub async fn get_transaction_details(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::transaction::TransactionDetailWithInfo>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let lang = state.settings.lock().await.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;

    Ok(transaction.get_transaction_details(user_id, transaction_id, &lang).await?)
}

#[tauri::command]
pub async fn add_transaction_detail(
    transaction_id: i64,
    category1_code: String,
    category2_code: Option<String>,
    category3_code: Option<String>,
    item_name: String,
    amount: i64,
    tax_rate: i32,
    tax_amount: i64,
    amount_including_tax: Option<i64>,
    product_id: Option<i64>,
    memo: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<i64, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    let request = services::transaction::SaveTransactionDetailRequest {
        detail_id: None,
        category1_code,
        category2_code,
        category3_code,
        item_name,
        amount,
        tax_rate,
        tax_amount,
        amount_including_tax,
        product_id,
        memo,
    };

    Ok(transaction.add_transaction_detail(user_id, transaction_id, request).await?)
}

#[tauri::command]
pub async fn update_transaction_detail(
    detail_id: i64,
    category1_code: String,
    category2_code: Option<String>,
    category3_code: Option<String>,
    item_name: String,
    amount: i64,
    tax_rate: i32,
    tax_amount: i64,
    amount_including_tax: Option<i64>,
    product_id: Option<i64>,
    memo: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    let request = services::transaction::SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        category1_code,
        category2_code,
        category3_code,
        item_name,
        amount,
        tax_rate,
        tax_amount,
        amount_including_tax,
        product_id,
        memo,
    };

    Ok(transaction.update_transaction_detail(user_id, detail_id, request).await?)
}

#[tauri::command]
pub async fn delete_transaction_detail(
    detail_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction.delete_transaction_detail(user_id, detail_id).await?)
}

/// Compute the TOTAL_AMOUNT a transaction header *should* have based on its
/// current details and saved tax rounding setting. The frontend uses this
/// after a detail edit (or a tax-setting change) to decide whether to prompt
/// the user before overwriting the cached header total. Returns `null` for a
/// header without details (nothing to recommend).
#[tauri::command]
pub async fn compute_recommended_transaction_total(
    transaction_id: i64,
    state: tauri::State<'_, AppState>,
) -> Result<Option<i64>, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction
        .compute_recommended_total(user_id, transaction_id)
        .await?)
}

/// Overwrite a transaction header's TOTAL_AMOUNT without touching other
/// fields. The frontend calls this once the user confirms a recalculation
/// prompt; passing the user-decided value (rather than recomputing on the
/// backend) keeps the prompt's displayed value as the source of truth.
#[tauri::command]
pub async fn update_transaction_header_total(
    transaction_id: i64,
    total_amount: i64,
    state: tauri::State<'_, AppState>,
) -> Result<(), api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction
        .update_transaction_header_total(user_id, transaction_id, total_amount)
        .await?)
}

/// Walk every transaction header for the current user, recompute its
/// `TOTAL_AMOUNT` from the latest details, and persist the result. A file
/// backup of the live DB is taken first so the frontend can offer a one-
/// click rollback via `restore_totals_from_backup` without the user having
/// to find the backup in the filesystem themselves.
#[tauri::command]
pub async fn recalculate_all_transaction_totals(
    state: tauri::State<'_, AppState>,
) -> Result<services::transaction::RecalculationSummary, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction
        .recalculate_all_transaction_totals(user_id)
        .await?)
}

/// Roll back the `TOTAL_AMOUNT` column of every header for the current user
/// to the values stored in `backup_path`. Used immediately after
/// `recalculate_all_transaction_totals` if the user changes their mind, or
/// later if anomalies surface. The command only ever touches `TOTAL_AMOUNT`
/// — details, memos, audit fields and the rest of the schema are
/// untouched, so a rollback cannot delete data the user has typed in
/// since the recalculation.
#[tauri::command]
pub async fn restore_totals_from_backup(
    backup_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<services::transaction::RestoreSummary, api_error::ApiError> {
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let transaction = user_database.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction
        .restore_totals_from_backup(user_id, &backup_path)
        .await?)
}

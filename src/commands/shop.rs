use crate::AppState;
use crate::api_error;
use crate::services;
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn get_shops(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::shop::Shop>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::shop::get_shops(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
pub async fn add_shop(
    shop_name: String,
    memo: Option<String>,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::shop::AddShopRequest {
        shop_name,
        memo,
        is_disabled,
    };

    services::shop::add_shop(db.pool(), user_id, request).await
}

#[tauri::command]
pub async fn update_shop(
    shop_id: i64,
    shop_name: String,
    memo: Option<String>,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::shop::UpdateShopRequest {
        shop_name,
        memo,
        display_order,
        is_disabled,
    };

    services::shop::update_shop(db.pool(), user_id, shop_id, request).await
}

#[tauri::command]
pub async fn delete_shop(
    shop_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::shop::delete_shop(db.pool(), user_id, shop_id).await
}

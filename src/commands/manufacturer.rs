use crate::AppState;
use crate::api_error;
use crate::services;
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn get_manufacturers(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::manufacturer::Manufacturer>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::manufacturer::get_manufacturers(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
pub async fn add_manufacturer(
    manufacturer_name: String,
    memo: Option<String>,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::manufacturer::AddManufacturerRequest {
        manufacturer_name,
        memo,
        is_disabled,
    };

    services::manufacturer::add_manufacturer(db.pool(), user_id, request).await
}

#[tauri::command]
pub async fn update_manufacturer(
    manufacturer_id: i64,
    manufacturer_name: String,
    memo: Option<String>,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::manufacturer::UpdateManufacturerRequest {
        manufacturer_name,
        memo,
        display_order,
        is_disabled,
    };

    services::manufacturer::update_manufacturer(db.pool(), user_id, manufacturer_id, request).await
}

#[tauri::command]
pub async fn delete_manufacturer(
    manufacturer_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::manufacturer::delete_manufacturer(db.pool(), user_id, manufacturer_id).await
}

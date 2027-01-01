use crate::AppState;
use crate::api_error;
use crate::services;
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn get_products(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::product::Product>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::product::get_products(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
pub async fn add_product(
    product_name: String,
    manufacturer_id: Option<i64>,
    memo: Option<String>,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::product::AddProductRequest {
        product_name,
        manufacturer_id,
        memo,
        is_disabled,
    };

    services::product::add_product(db.pool(), user_id, request).await
}

#[tauri::command]
pub async fn update_product(
    product_id: i64,
    product_name: String,
    manufacturer_id: Option<i64>,
    memo: Option<String>,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;

    let request = services::product::UpdateProductRequest {
        product_name,
        manufacturer_id,
        memo,
        display_order,
        is_disabled,
    };

    services::product::update_product(db.pool(), user_id, product_id, request).await
}

#[tauri::command]
pub async fn delete_product(
    product_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    services::product::delete_product(db.pool(), user_id, product_id).await
}

/// Product suggestions for the detail item-name field. The categories of the
/// detail being entered are optional and only affect the ranking.
#[tauri::command]
pub async fn search_products_by_name(
    query: String,
    category1_code: Option<String>,
    category2_code: Option<String>,
    category3_code: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::product::Product>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let db = &user_database;
    let category = services::product::SuggestCategory {
        category1_code,
        category2_code,
        category3_code,
    };
    services::product::suggest_products(db.pool(), user_id, &query, &category).await
}

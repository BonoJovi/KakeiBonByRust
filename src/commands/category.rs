use crate::AppState;
use crate::api_error;
use crate::services;
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn get_category_tree_with_lang(
    lang_code: String,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.get_category_tree(user_id, &lang_code).await?)
}

#[tauri::command]
pub async fn get_category_tree_all_with_lang(
    lang_code: String,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.get_category_tree_all(user_id, &lang_code).await?)
}

#[tauri::command]
pub async fn enable_category2(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.enable_category2(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
pub async fn enable_category3(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.enable_category3(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
pub async fn add_category2(
    category1_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.add_category2(user_id, &category1_code, &name_ja, &name_en).await?)
}

#[tauri::command]
pub async fn add_category3(
    category1_code: String,
    category2_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.add_category3(user_id, &category1_code, &category2_code, &name_ja, &name_en).await?)
}

#[tauri::command]
pub async fn get_category2_for_edit(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<services::category::CategoryForEdit, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.get_category2_for_edit(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
pub async fn get_category3_for_edit(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<services::category::CategoryForEdit, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.get_category3_for_edit(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
pub async fn update_category2(
    category1_code: String,
    category2_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.update_category2_i18n(user_id, &category1_code, &category2_code, &name_ja, &name_en).await?)
}

#[tauri::command]
pub async fn update_category3(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.update_category3_i18n(user_id, &category1_code, &category2_code, &category3_code, &name_ja, &name_en).await?)
}

#[tauri::command]
pub async fn move_category2_up(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.move_category2_up(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
pub async fn move_category2_down(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.move_category2_down(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
pub async fn move_category3_up(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.move_category3_up(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
pub async fn move_category3_down(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.move_category3_down(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
pub async fn disable_category2(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.disable_category2(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
pub async fn disable_category3(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let category = user_database.category.lock().await;
    Ok(category.disable_category3(user_id, &category1_code, &category2_code, &category3_code).await?)
}

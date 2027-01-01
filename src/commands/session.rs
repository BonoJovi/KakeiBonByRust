use crate::AppState;
use crate::consts;
use crate::services;

#[tauri::command]
pub fn get_current_session_user(state: tauri::State<'_, AppState>) -> Result<Option<services::session::User>, String> {
    Ok(state.session.get_user())
}

#[tauri::command]
pub fn is_session_authenticated(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    Ok(state.session.is_authenticated())
}

#[tauri::command]
pub fn set_session_source_screen(
    source_screen: String,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    if !consts::VALID_SOURCE_SCREENS.contains(&source_screen.as_str()) {
        return Err(format!("Invalid source screen: {}", source_screen));
    }
    state.session.set_source_screen(source_screen);
    Ok(())
}

#[tauri::command]
pub fn get_session_source_screen(state: tauri::State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.session.get_source_screen())
}

#[tauri::command]
pub fn clear_session_source_screen(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_source_screen();
    Ok(())
}

#[tauri::command]
pub fn set_session_category1_code(
    category1_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    state.session.set_category1_code(category1_code);
    Ok(())
}

#[tauri::command]
pub fn get_session_category1_code(state: tauri::State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.session.get_category1_code())
}

#[tauri::command]
pub fn clear_session_category1_code(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_category1_code();
    Ok(())
}

#[tauri::command]
pub fn set_session_modal_state(
    modal_state: String,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    state.session.set_modal_state(modal_state);
    Ok(())
}

#[tauri::command]
pub fn get_session_modal_state(state: tauri::State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.session.get_modal_state())
}

#[tauri::command]
pub fn clear_session_modal_state(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_modal_state();
    Ok(())
}

#[tauri::command]
pub async fn clear_session(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_all();
    super::close_user_database(&state).await;
    Ok(())
}

mod db;
mod validation;
mod consts;
mod security;
mod crypto;
mod settings;
mod sql_queries;
mod api_error;
mod services {
    pub mod auth;
    pub mod user_management;
    pub mod encryption;
    pub mod category;
    pub mod i18n;
    pub mod transaction;
    pub mod account;
    pub mod shop;
    pub mod manufacturer;
    pub mod product;
    pub mod session;
    pub mod aggregation;
    pub mod recurring;
    pub mod period;
    pub mod holiday;
    pub mod master_data;
    pub mod like_escape;
}

#[cfg(test)]
#[path = "unit_tests/test_helpers.rs"]
mod test_helpers;

#[cfg(test)]
#[path = "unit_tests/validation_tests.rs"]
mod validation_tests;

#[cfg(test)]
mod font_size_tests;

use std::sync::Arc;
use tokio::sync::Mutex;
use tauri::Manager;
use db::Database;
use services::auth::AuthService;
use services::user_management::UserManagementService;
use services::encryption::EncryptionService;
use services::i18n::I18nService;
use services::category::CategoryService;
use services::transaction::TransactionService;
use services::recurring::RecurringService;
use services::session::SessionState;
use settings::SettingsManager;
use validation::{validate_password, validate_password_confirmation};
use crate::consts::{LANG_ENGLISH, LANG_JAPANESE, LANG_DEFAULT, FONT_SIZE_SMALL, FONT_SIZE_MEDIUM, FONT_SIZE_LARGE, FONT_SIZE_DEFAULT};

pub struct AppState {
    pub db: Arc<Database>,
    pub auth: Arc<Mutex<AuthService>>,
    pub user_mgmt: Arc<Mutex<UserManagementService>>,
    pub encryption: Arc<Mutex<EncryptionService>>,
    pub settings: Arc<Mutex<SettingsManager>>,
    pub i18n: Arc<Mutex<I18nService>>,
    pub category: Arc<Mutex<CategoryService>>,
    pub transaction: Arc<Mutex<TransactionService>>,
    pub recurring: Arc<Mutex<RecurringService>>,
    pub session: Arc<SessionState>,
}

/// Helper function to get user_id from session
/// Returns error if user is not authenticated
fn get_session_user_id(state: &tauri::State<'_, AppState>) -> Result<i64, String> {
    match state.session.get_user() {
        Some(user) => Ok(user.user_id),
        None => Err("User not authenticated. Please login first.".to_string()),
    }
}

/// Helper function to get the authenticated session user
fn get_session_user(
    state: &tauri::State<'_, AppState>
) -> Result<services::session::User, String> {
    state
        .session
        .get_user()
        .ok_or_else(|| "User not authenticated. Please login first.".to_string())
}

/// Helper function requiring an authenticated administrator session
fn require_admin_session(state: &tauri::State<'_, AppState>) -> Result<(), String> {
    let user = get_session_user(state)?;
    if user.role == consts::ROLE_ADMIN {
        Ok(())
    } else {
        Err("Administrator privileges are required for this operation.".to_string())
    }
}

/// Whether a user may be renamed without the current password: only by
/// an administrator renaming someone else, who cannot know that user's
/// password. Users renaming themselves (the administrator included) must
/// use the `*_with_reencryption` command, which checks the current
/// password against the stored hash before renaming.
fn check_rename_without_password(
    session_user_id: i64,
    session_is_admin: bool,
    target_user_id: i64,
) -> Result<(), String> {
    if target_user_id == session_user_id {
        return Err("Your current password is required to change your own account.".to_string());
    }
    if !session_is_admin {
        return Err("Administrator privileges are required for this operation.".to_string());
    }
    Ok(())
}

#[tauri::command]
async fn login_user(
    username: String,
    password: String,
    state: tauri::State<'_, AppState>
) -> Result<services::session::User, api_error::ApiError> {
    // Every login attempt starts from a clean session so no user or
    // side-trip state from a previous login can leak into the new one
    state.session.clear_all();

    let auth = state.auth.lock().await;

    // PR14 (Fable-5 #21): `Ok(None)` (wrong username/password) and
    // `Err(AuthError::…)` (DB / crypto failure) each map to a
    // distinct ApiError code so the frontend can render a localised
    // message per outcome instead of appending the English `err`
    // string to a Japanese label.
    match auth.authenticate_user(&username, &password).await? {
        Some(user) => {
            let session_user = services::session::User {
                user_id: user.user_id,
                name: user.name.clone(),
                role: user.role,
            };
            state.session.set_user(session_user.clone());
            Ok(session_user)
        }
        None => Err(api_error::ApiError::auth_invalid_credentials()),
    }
}

#[tauri::command]
async fn register_admin(
    username: String,
    password: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    validate_password(&password).map_err(api_error::ApiError::validation)?;

    let auth = state.auth.lock().await;

    // Admin registration is only allowed during first-run setup.
    if auth.has_users().await? {
        return Err(api_error::ApiError::auth_setup_completed(
            "Setup already completed. Admin registration is disabled.",
        ));
    }

    auth.register_admin_user(&username, &password).await?;
    Ok("Admin user registered successfully".to_string())
}

#[tauri::command]
async fn register_user(
    username: String,
    password: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    validate_password(&password).map_err(api_error::ApiError::validation)?;

    // Only an authenticated user may complete the initial general-user setup
    get_session_user(&state).map_err(api_error::ApiError::validation)?;

    let auth = state.auth.lock().await;

    // General-user registration through this command is setup-only;
    // later accounts are created via `create_general_user` (admin only).
    if auth.has_general_users().await? {
        return Err(api_error::ApiError::auth_setup_completed(
            "User setup already completed. Use user management instead.",
        ));
    }

    auth.register_user(&username, &password).await?;
    Ok("User registered successfully".to_string())
}

#[tauri::command]
async fn check_needs_setup(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let auth = state.auth.lock().await;
    
    match auth.has_users().await {
        Ok(has_users) => Ok(!has_users),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

#[tauri::command]
async fn check_needs_user_setup(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let auth = state.auth.lock().await;
    
    match auth.has_general_users().await {
        Ok(has_general_users) => Ok(!has_general_users),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

#[tauri::command]
fn handle_quit<R: tauri::Runtime>(handle: tauri::AppHandle<R>) {
    handle.cleanup_before_exit();
    handle.exit(0);
}

// ============================================================================
// Session Management Commands
// ============================================================================

#[tauri::command]
fn get_current_session_user(state: tauri::State<'_, AppState>) -> Result<Option<services::session::User>, String> {
    Ok(state.session.get_user())
}

#[tauri::command]
fn is_session_authenticated(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    Ok(state.session.is_authenticated())
}

#[tauri::command]
fn set_session_source_screen(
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
fn get_session_source_screen(state: tauri::State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.session.get_source_screen())
}

#[tauri::command]
fn clear_session_source_screen(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_source_screen();
    Ok(())
}

#[tauri::command]
fn set_session_category1_code(
    category1_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    state.session.set_category1_code(category1_code);
    Ok(())
}

#[tauri::command]
fn get_session_category1_code(state: tauri::State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.session.get_category1_code())
}

#[tauri::command]
fn clear_session_category1_code(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_category1_code();
    Ok(())
}

#[tauri::command]
fn set_session_modal_state(
    modal_state: String,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    state.session.set_modal_state(modal_state);
    Ok(())
}

#[tauri::command]
fn get_session_modal_state(state: tauri::State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.session.get_modal_state())
}

#[tauri::command]
fn clear_session_modal_state(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_modal_state();
    Ok(())
}

#[tauri::command]
fn clear_session(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session.clear_all();
    Ok(())
}

#[tauri::command]
async fn test_db_connection(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let db = &state.db;
    match sqlx::query(sql_queries::DB_TEST_CONNECTION)
        .fetch_one(db.pool())
        .await
    {
        Ok(_) => Ok("Database connection successful!".to_string()),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

#[tauri::command]
fn validate_password_frontend(password: String) -> Result<(), String> {
    validate_password(&password)
}

#[tauri::command]
fn validate_passwords_frontend(password: String, password_confirm: String) -> Result<(), String> {
    validate_password(&password)?;
    validate_password_confirmation(&password, &password_confirm)?;
    Ok(())
}

#[tauri::command]
async fn list_users(state: tauri::State<'_, AppState>) -> Result<Vec<serde_json::Value>, api_error::ApiError> {
    let session_user = get_session_user(&state).map_err(api_error::ApiError::validation)?;
    let is_admin = session_user.role == consts::ROLE_ADMIN;
    let user_mgmt = state.user_mgmt.lock().await;

    let users = user_mgmt.list_users().await?;
    // Non-admin sessions may only see their own account
    let json_users: Vec<serde_json::Value> = users.into_iter()
        .filter(|u| is_admin || u.user_id == session_user.user_id)
        .map(|u| {
            serde_json::json!({
                "user_id": u.user_id,
                "name": u.name,
                "role": u.role,
                "entry_dt": u.entry_dt,
                "update_dt": u.update_dt,
            })
        }).collect();
    Ok(json_users)
}

#[tauri::command]
async fn get_user(
    user_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    // Admins may query any user; other sessions only themselves
    let session_user = get_session_user(&state).map_err(api_error::ApiError::validation)?;
    if session_user.role != consts::ROLE_ADMIN && session_user.user_id != user_id {
        return Err(api_error::ApiError::validation("Administrator privileges are required for this operation."));
    }

    let user_mgmt = state.user_mgmt.lock().await;
    let user = user_mgmt.get_user(user_id).await?;
    Ok(serde_json::json!({
        "user_id": user.user_id,
        "name": user.name,
        "role": user.role,
        "entry_dt": user.entry_dt,
        "update_dt": user.update_dt,
    }))
}

#[tauri::command]
async fn create_general_user(
    username: String,
    password: String,
    state: tauri::State<'_, AppState>
) -> Result<i64, api_error::ApiError> {
    require_admin_session(&state).map_err(api_error::ApiError::validation)?;
    validate_password(&password).map_err(api_error::ApiError::validation)?;

    let user_mgmt = state.user_mgmt.lock().await;

    // register_general_user creates the user, its unspecified master data
    // and its default categories in one transaction (latent-audit L26).
    let user_id = user_mgmt.register_general_user(&username, &password).await?;
    Ok(user_id)
}

#[tauri::command]
async fn update_general_user_info(
    user_id: i64,
    username: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    // Rename-only path. Password changes intentionally do not go
    // through this command — the frontend must call
    // `update_general_user_with_reencryption` so the re-encryption and
    // `USERS.PAW` update commit as one atomic step
    // (Fable-5 review #1, #5).
    //
    // Fable-5 review #19 — the target `user_id` comes from the frontend
    // so an administrator can rename other users from the
    // user-management screen. Renaming oneself needs the current
    // password, so it goes through `update_general_user_with_reencryption`
    // instead.
    let session_user = get_session_user(&state).map_err(api_error::ApiError::validation)?;
    check_rename_without_password(
        session_user.user_id,
        session_user.role == consts::ROLE_ADMIN,
        user_id,
    ).map_err(api_error::ApiError::validation)?;

    let user_mgmt = state.user_mgmt.lock().await;
    user_mgmt.update_general_user(
        user_id,
        username.as_deref(),
    ).await?;
    Ok(())
}

/// An administrator sets a new password for a general user who forgot
/// theirs (latent-audit L23). The target's current password is not needed,
/// so this is limited to an administrator acting on someone else, exactly
/// like the rename-only path; changing one's own password still needs the
/// current one. `username` renames the user in the same transaction.
#[tauri::command]
async fn reset_general_user_password(
    user_id: i64,
    username: Option<String>,
    new_password: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let session_user = get_session_user(&state).map_err(api_error::ApiError::validation)?;
    check_rename_without_password(
        session_user.user_id,
        session_user.role == consts::ROLE_ADMIN,
        user_id,
    ).map_err(api_error::ApiError::validation)?;
    validate_password(&new_password).map_err(api_error::ApiError::validation)?;

    let user_mgmt = state.user_mgmt.lock().await;
    user_mgmt.reset_general_user_password(
        user_id,
        &new_password,
        username.as_deref(),
    ).await?;
    Ok(())
}

#[tauri::command]
async fn update_general_user_with_reencryption(
    old_password: String,
    username: Option<String>,
    new_password: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    if let Some(ref pwd) = new_password {
        validate_password(pwd).map_err(api_error::ApiError::validation)?;
    }

    let user_mgmt = state.user_mgmt.lock().await;
    user_mgmt.update_general_user_with_password(
        user_id,
        &old_password,
        username.as_deref(),
        new_password.as_deref()
    ).await?;
    Ok(())
}

#[tauri::command]
async fn update_admin_user_info(
    user_id: i64,
    username: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    // Rename-only path. See `update_general_user_info` for the
    // password-routing and Fable-5 #19 authorization contract.
    let session_user = get_session_user(&state).map_err(api_error::ApiError::validation)?;
    check_rename_without_password(
        session_user.user_id,
        session_user.role == consts::ROLE_ADMIN,
        user_id,
    ).map_err(api_error::ApiError::validation)?;

    let user_mgmt = state.user_mgmt.lock().await;
    user_mgmt.update_admin_user(
        user_id,
        username.as_deref(),
    ).await?;
    Ok(())
}

#[tauri::command]
async fn update_admin_user_with_reencryption(
    old_password: String,
    username: Option<String>,
    new_password: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    if let Some(ref pwd) = new_password {
        validate_password(pwd).map_err(api_error::ApiError::validation)?;
    }

    let user_mgmt = state.user_mgmt.lock().await;
    user_mgmt.update_admin_user_with_password(
        user_id,
        &old_password,
        username.as_deref(),
        new_password.as_deref()
    ).await?;
    Ok(())
}

#[tauri::command]
async fn delete_general_user_info(
    user_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    require_admin_session(&state).map_err(api_error::ApiError::validation)?;
    let user_mgmt = state.user_mgmt.lock().await;
    user_mgmt.delete_general_user(user_id).await?;
    Ok(())
}

#[tauri::command]
async fn list_encrypted_fields(
    state: tauri::State<'_, AppState>
) -> Result<Vec<serde_json::Value>, String> {
    require_admin_session(&state)?;
    let encryption = state.encryption.lock().await;
    
    match encryption.get_encrypted_fields().await {
        Ok(fields) => {
            let json_fields: Vec<serde_json::Value> = fields.into_iter().map(|f| {
                serde_json::json!({
                    "field_id": f.field_id,
                    "table_name": f.table_name,
                    "column_name": f.column_name,
                    "description": f.description,
                    "is_active": f.is_active,
                })
            }).collect();
            Ok(json_fields)
        }
        Err(e) => Err(format!("Failed to list encrypted fields: {}", e)),
    }
}

#[tauri::command]
async fn register_encrypted_field(
    table_name: String,
    column_name: String,
    description: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<i64, String> {
    require_admin_session(&state)?;
    let encryption = state.encryption.lock().await;
    
    match encryption.register_encrypted_field(
        &table_name,
        &column_name,
        description.as_deref()
    ).await {
        Ok(field_id) => Ok(field_id),
        Err(e) => Err(format!("Failed to register encrypted field: {}", e)),
    }
}

/// Validate a language name/code and normalize it to a stored language code.
fn normalize_language(language: &str) -> Result<&'static str, String> {
    match language {
        "English" | "en" => Ok(LANG_ENGLISH),
        "日本語" | "Japanese" | "ja" => Ok(LANG_JAPANESE),
        _ => Err("Invalid language".to_string()),
    }
}

/// Validate a font size keyword or custom percentage (50-200).
fn normalize_font_size(font_size: &str) -> Result<String, String> {
    match font_size {
        FONT_SIZE_SMALL | FONT_SIZE_MEDIUM | FONT_SIZE_LARGE => Ok(font_size.to_string()),
        _ => match font_size.parse::<u32>() {
            Ok(percent) if (50..=200).contains(&percent) => Ok(font_size.to_string()),
            _ => Err("Invalid font size: must be 'small', 'medium', 'large', or a percentage between 50 and 200".to_string()),
        },
    }
}

#[tauri::command]
async fn set_language(
    language: String,
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    let mut settings = state.settings.lock().await;
    let i18n = state.i18n.lock().await;
    
    // Validate and normalize language code
    let lang_code = normalize_language(&language)?;
    
    // Save language setting
    settings.set("language", lang_code)
        .map_err(|e| format!("Failed to set language: {}", e))?;
    settings.save()
        .map_err(|e| format!("Failed to save settings: {}", e))?;
    
    // Get localized language name
    let lang_key = format!("lang.name.{}", lang_code);
    let lang_name = i18n.get(&lang_key, lang_code)
        .await
        .unwrap_or_else(|_| lang_code.to_string());
    
    // Get confirmation message with parameter substitution
    let message = i18n.get_with_params("msg.lang_changed", lang_code, &[&lang_name])
        .await
        .unwrap_or_else(|_| format!("Language changed to {}.", lang_name));
    
    Ok(message)
}

#[tauri::command]
async fn get_language(
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    let settings = state.settings.lock().await;
    
    match settings.get_string("language") {
        Ok(lang) => Ok(lang),
        Err(_) => Ok(LANG_DEFAULT.to_string()),
    }
}

#[tauri::command]
async fn get_i18n_resource(
    key: String,
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    let settings = state.settings.lock().await;
    let i18n = state.i18n.lock().await;
    
    let lang_code = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());
    
    i18n.get(&key, &lang_code)
        .await
        .map_err(|e| format!("Failed to get resource: {}", e))
}

#[tauri::command]
async fn get_i18n_resources_by_category(
    category: String,
    state: tauri::State<'_, AppState>
) -> Result<std::collections::HashMap<String, String>, String> {
    let settings = state.settings.lock().await;
    let i18n = state.i18n.lock().await;
    
    let lang_code = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());
    
    i18n.get_by_category(&lang_code, &category)
        .await
        .map_err(|e| format!("Failed to get resources: {}", e))
}

#[tauri::command]
async fn get_translations(
    language: String,
    state: tauri::State<'_, AppState>
) -> Result<std::collections::HashMap<String, String>, String> {
    let i18n = state.i18n.lock().await;
    
    i18n.get_all(&language)
        .await
        .map_err(|e| format!("Failed to get translations: {}", e))
}

#[tauri::command]
async fn get_user_settings(
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, String> {
    let settings = state.settings.lock().await;
    
    let mut result = serde_json::Map::new();
    let language = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());
    result.insert("language".to_string(), serde_json::Value::String(language));
    
    let font_size = settings.get_string("font_size")
        .unwrap_or_else(|_| FONT_SIZE_DEFAULT.to_string());
    result.insert("font_size".to_string(), serde_json::Value::String(font_size));
    
    Ok(serde_json::Value::Object(result))
}

#[tauri::command]
async fn update_user_settings(
    settings: serde_json::Value,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    let mut settings_mgr = state.settings.lock().await;

    let obj = settings.as_object()
        .ok_or_else(|| "Settings must be a JSON object".to_string())?;

    // Validate every entry before applying any of them, so a rejected entry
    // cannot leave earlier entries applied in memory but never saved to disk
    let mut normalized_entries = Vec::with_capacity(obj.len());
    for (key, value) in obj {
        let raw = value.as_str()
            .ok_or_else(|| format!("Setting {} must be a string", key))?;

        let normalized = match key.as_str() {
            "language" => normalize_language(raw)?.to_string(),
            "font_size" => normalize_font_size(raw)?,
            _ => return Err(format!("Unknown setting: {}", key)),
        };

        normalized_entries.push((key.clone(), normalized));
    }

    for (key, normalized) in &normalized_entries {
        settings_mgr.set(key, normalized)
            .map_err(|e| format!("Failed to set {}: {}", key, e))?;
    }

    // Persist to disk so the change survives an application restart
    settings_mgr.save()
        .map_err(|e| format!("Failed to save settings: {}", e))?;

    Ok(())
}

/// v2.4.0: 月次サイクル境界を holiday_shift 適用込みで返す。
/// shift が None なら祝日テーブルアクセスを省略する。
///
/// PR6 (Fable-5 #22): every entry point that reaches `services::period`
/// went through here with an unvalidated `month`. On the `HolidayShift::
/// None` fast path the frontend could send `month = 13`, which walked
/// into `resolve_day_or_end(_, 14, _)` → `end_of_month(_, 14)` and
/// panicked on `.expect("end_of_month: year/month must be valid")`.
/// Reject invalid months before either branch runs so no path below can
/// crash the backend thread. Out-of-range years are reported the same way
/// (latent-audit L10).
async fn monthly_bounds_with_shift_for(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    shift: services::holiday::HolidayShift,
) -> Result<(chrono::NaiveDate, chrono::NaiveDate), String> {
    if !(1..=12).contains(&month) {
        return Err(format!("Invalid month: {} (expected 1..=12)", month));
    }

    // The period helpers return None for a year chrono cannot represent
    // (latent-audit L10: they used to panic on `.expect`).
    let invalid_year = || format!("Invalid year: {}", year);

    if matches!(shift, services::holiday::HolidayShift::None) {
        return services::period::monthly_period_bounds(year, month, start_day)
            .ok_or_else(invalid_year);
    }

    let raw_start = chrono::NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| format!("Invalid year/month: {}/{}", year, month))?;
    let (next_year, next_month) = if month == 12 {
        (year.checked_add(1).ok_or_else(invalid_year)?, 1)
    } else {
        (year, month + 1)
    };
    // The holiday window only needs to reach past the period; when the month
    // after next is beyond chrono's range, the last representable date will
    // do (CodeRabbit on #153).
    let raw_end = services::period::end_of_month(next_year, next_month)
        .unwrap_or(chrono::NaiveDate::MAX);

    let holidays = services::holiday::fetch_holidays(pool, user_id, raw_start, raw_end)
        .await
        .map_err(|e| format!("Failed to load holidays: {}", e))?;

    services::period::monthly_period_bounds_with_shift(year, month, start_day, shift, &holidays)
        .ok_or_else(invalid_year)
}

async fn fetch_period_settings(
    pool: &sqlx::SqlitePool,
    user_id: i64,
) -> Result<(u32, u32, u32, services::holiday::HolidayShift), String> {
    let row: (i64, i64, i64, i64) = sqlx::query_as(sql_queries::USER_GET_PERIOD_SETTINGS)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Failed to load period settings: {}", e))?;
    let shift = services::holiday::HolidayShift::from_db_value(row.3 as i32)
        .unwrap_or(services::holiday::HolidayShift::None);
    Ok((row.0 as u32, row.1 as u32, row.2 as u32, shift))
}

#[tauri::command]
async fn get_user_period_settings(
    state: tauri::State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let (month_day, year_month, year_day, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;
    Ok(serde_json::json!({
        "month_period_start_day": month_day,
        "year_period_start_month": year_month,
        "year_period_start_day": year_day,
        "month_period_holiday_shift": month_shift.to_db_value(),
    }))
}

/// v2.4.0: 月次サイクル境界（shift 適用済み）を返す。
/// フロントエンド側でラベル文字列を組み立てる際の真実の源泉。
#[tauri::command]
async fn get_monthly_period_bounds(
    year: i32,
    month: u32,
    state: tauri::State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let (month_start_day, _, _, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;
    let (start, end) = monthly_bounds_with_shift_for(
        db.pool(),
        user_id,
        year,
        month,
        month_start_day,
        month_shift,
    )
    .await?;
    Ok(serde_json::json!({
        "start": start.format("%Y-%m-%d").to_string(),
        "end": end.format("%Y-%m-%d").to_string(),
    }))
}

#[tauri::command]
async fn update_user_period_settings(
    month_period_start_day: i64,
    year_period_start_month: i64,
    year_period_start_day: i64,
    month_period_holiday_shift: i64,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let user_id = get_session_user_id(&state)?;
    let month_day = validation::validate_period_start_day(month_period_start_day)?;
    let year_month = validation::validate_period_start_month(year_period_start_month)?;
    let year_day = validation::validate_period_start_day(year_period_start_day)?;
    let month_shift =
        validation::validate_month_period_holiday_shift(month_period_holiday_shift)?;

    let db = &state.db;
    sqlx::query(sql_queries::USER_UPDATE_PERIOD_SETTINGS)
        .bind(month_day as i64)
        .bind(year_month as i64)
        .bind(year_day as i64)
        .bind(month_shift as i64)
        .bind(user_id)
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to update period settings: {}", e))?;
    Ok(())
}

#[tauri::command]
async fn get_available_languages(
    state: tauri::State<'_, AppState>
) -> Result<Vec<String>, String> {
    let i18n = state.i18n.lock().await;
    
    i18n.get_available_languages()
        .await
        .map_err(|e| format!("Failed to get available languages: {}", e))
}

#[tauri::command]
async fn get_language_names(
    state: tauri::State<'_, AppState>
) -> Result<Vec<(String, String)>, String> {
    let i18n = state.i18n.lock().await;

    let lang_codes = i18n.get_available_languages()
        .await
        .map_err(|e| format!("Failed to get available languages: {}", e))?;

    // Each language is shown in its OWN locale (native name), so the menu
    // reads the same regardless of the currently-selected UI language.
    // Same convention as GitHub's language switcher and Wikipedia's interlanguage links.
    let mut language_names = Vec::new();
    for lang_code in lang_codes {
        let key = format!("lang.name.{}", lang_code);
        if let Ok(name) = i18n.get(&key, &lang_code).await {
            language_names.push((lang_code, name));
        }
    }

    // Sort by language code to maintain consistent order
    language_names.sort_by(|a, b| a.0.cmp(&b.0));

    Ok(language_names)
}

#[tauri::command]
async fn set_font_size(
    font_size: String,
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    let mut settings = state.settings.lock().await;
    let i18n = state.i18n.lock().await;
    
    // Validate font size
    let size = normalize_font_size(&font_size)?;
    
    // Save font size setting
    settings.set("font_size", &size)
        .map_err(|e| format!("Failed to set font size: {}", e))?;
    settings.save()
        .map_err(|e| format!("Failed to save settings: {}", e))?;
    
    // Get current language for response message
    let lang_code = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());
    
    // Get localized font size name
    let size_key = format!("font_size.{}", size);
    let size_name = i18n.get(&size_key, &lang_code)
        .await
        .unwrap_or_else(|_| size.to_string());
    
    // Get confirmation message with parameter substitution
    let message = i18n.get_with_params("msg.font_size_changed", &lang_code, &[&size_name])
        .await
        .unwrap_or_else(|_| format!("Font size changed to {}.", size_name));
    
    Ok(message)
}

#[tauri::command]
async fn get_font_size(
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    let settings = state.settings.lock().await;
    
    match settings.get_string("font_size") {
        Ok(size) => Ok(size),
        Err(_) => Ok(FONT_SIZE_DEFAULT.to_string()),
    }
}

#[tauri::command]
async fn center_window(window: tauri::Window) -> Result<(), String> {
    window.center().map_err(|e| format!("Failed to center window: {}", e))
}

// Force fcitx5 into direct (keyboard) input on Linux. ibus already honors
// `inputmode="latin"` + `lang="en"` on the username field, but fcitx5 ignores
// those hints — see Issue #56 and the 2026-05-23 AI summary that recommended
// `fcitx5-remote -c` as the canonical "switch to direct input" API.
//
// Strategy:
//   1) `fcitx5-remote -c` — closes the active IM, switching the focused
//       input context to direct keyboard mode. This is the most reliable
//       on fcitx5 setups (works regardless of whether the user's first
//       keyboard layout is keyboard-jp or keyboard-us).
//   2) DBus `org.fcitx.Fcitx.Controller1.Deactivate` — fallback for cases
//       where fcitx5-remote isn't on PATH but the DBus service is up.
//
// All failures are swallowed: ibus users, fcitx5-not-running, missing tools
// should all be silent no-ops rather than surface as errors.
#[cfg(target_os = "linux")]
#[tauri::command]
fn deactivate_fcitx_ime() -> Result<(), String> {
    use std::process::Command;

    if Command::new("fcitx5-remote").arg("-c").output().is_ok() {
        return Ok(());
    }

    let _ = Command::new("dbus-send")
        .args([
            "--session",
            "--type=method_call",
            "--dest=org.fcitx.Fcitx5",
            "/controller",
            "org.fcitx.Fcitx.Controller1.Deactivate",
        ])
        .output();
    Ok(())
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn deactivate_fcitx_ime() -> Result<(), String> {
    Ok(())
}

// A window the user maximized or made fullscreen is left alone: the fit runs
// on every page load, and breaking out of a state the user chose on each
// screen change was the bug (the window kept dropping back to its default
// size). The fit is only for a normal window.
#[cfg(any(target_os = "linux", target_os = "windows", test))]
fn keep_user_window_state(maximized: bool, fullscreen: bool) -> bool {
    maximized || fullscreen
}

// Resize the window to (width, height) and center it on the monitor it
// currently lives on. Implemented as a single synchronous command on purpose:
// the previous split-into-two-commands version raced the X11/XCB sequence
// counter across Tokio worker threads (`xcb_xlib_threads_sequence_lost`) and
// crashed the app. Keeping every GTK/X11 call inside a single command body
// — and using `std::thread::sleep` rather than `tokio::sleep().await` so we
// never yield to the runtime — ensures all X11 calls happen on the same
// thread. Linux-only; the frontend dispatches to fit_window_to_monitor_windows
// on Windows.
#[cfg(target_os = "linux")]
#[tauri::command]
fn fit_window_to_monitor(width: f64, height: f64, window: tauri::Window) -> Result<(), String> {
    use tauri::{LogicalPosition, LogicalSize};

    eprintln!("[fit_window_to_monitor] enter: requested={}x{}", width, height);

    // Snapshot every window state we can read. KDE/GNOME edge-tiling and
    // half-tile snaps don't always set is_maximized=true, so we need a
    // broader picture before deciding how to break out.
    let maximized = window.is_maximized().unwrap_or(false);
    let fullscreen = window.is_fullscreen().unwrap_or(false);
    let minimized = window.is_minimized().unwrap_or(false);
    let decorated = window.is_decorated().unwrap_or(true);
    let resizable = window.is_resizable().unwrap_or(true);
    eprintln!(
        "[fit_window_to_monitor] state: maximized={}, fullscreen={}, minimized={}, decorated={}, resizable={}",
        maximized, fullscreen, minimized, decorated, resizable
    );

    if keep_user_window_state(maximized, fullscreen) {
        eprintln!("[fit_window_to_monitor] maximized or fullscreen: left as it is");
        return Ok(());
    }

    let monitor = window
        .current_monitor()
        .map_err(|e| format!("Failed to get monitor: {}", e))?
        .ok_or_else(|| "No current monitor".to_string())?;

    let scale = window
        .scale_factor()
        .map_err(|e| format!("Failed to get scale: {}", e))?;
    let monitor_size = monitor.size().to_logical::<f64>(scale);
    let monitor_pos = monitor.position().to_logical::<f64>(scale);

    eprintln!(
        "[fit_window_to_monitor] monitor=({},{})+{}x{}, scale={}",
        monitor_pos.x, monitor_pos.y, monitor_size.width, monitor_size.height, scale
    );

    let target_w = width.min(monitor_size.width).max(800.0);
    let target_h = height.min(monitor_size.height).max(600.0);

    // Raise the minimum size to the target. Without this, WebKitGTK's natural
    // size hint shrinks the window down to roughly the content's intrinsic
    // width (~1140px on these screens) and set_size is silently ignored.
    // We restore the original minimum below after positioning.
    window
        .set_min_size(Some(LogicalSize::new(target_w, target_h)))
        .map_err(|e| format!("Failed to raise min_size: {}", e))?;
    eprintln!("[fit_window_to_monitor] raised min_size to {}x{}", target_w, target_h);

    window
        .set_size(LogicalSize::new(target_w, target_h))
        .map_err(|e| format!("Failed to resize window: {}", e))?;
    eprintln!("[fit_window_to_monitor] set_size done: {}x{}", target_w, target_h);

    // Give the WM time to acknowledge the new size before we read it back.
    // std::thread::sleep (not tokio::sleep) so we stay on the same thread —
    // an .await here would let Tokio resume us on a different worker, which
    // then races the X11 sequence counter.
    std::thread::sleep(std::time::Duration::from_millis(150));

    let window_outer = window
        .outer_size()
        .map_err(|e| format!("Failed to get window size: {}", e))?
        .to_logical::<f64>(scale);

    eprintln!(
        "[fit_window_to_monitor] outer_size after resize: {}x{}",
        window_outer.width, window_outer.height
    );

    // Center based on the real outer size (which includes WM decorations)
    // rather than the requested target — otherwise the decoration overhead
    // pushes the window off the right edge.
    let center_x = monitor_pos.x + (monitor_size.width - window_outer.width) / 2.0;
    let center_y = monitor_pos.y + (monitor_size.height - window_outer.height) / 2.0;

    eprintln!(
        "[fit_window_to_monitor] set_position to ({}, {})",
        center_x, center_y
    );

    window
        .set_position(LogicalPosition::new(center_x, center_y))
        .map_err(|e| format!("Failed to position window: {}", e))?;

    // Restore the original min size from tauri.conf.json so the user can
    // still shrink the window manually if they want to.
    window
        .set_min_size(Some(LogicalSize::new(1100.0, 600.0)))
        .map_err(|e| format!("Failed to restore min_size: {}", e))?;
    eprintln!("[fit_window_to_monitor] restored min_size to 1100x600");

    eprintln!("[fit_window_to_monitor] done");
    Ok(())
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn fit_window_to_monitor(_width: f64, _height: f64, _window: tauri::Window) -> Result<(), String> {
    Ok(())
}

// Windows / WebView2 variant of fit_window_to_monitor.
//
// WebView2 auto-resizes the window to each page's intrinsic content size on
// navigation, causing the window to "jump" between pages. We deterministically
// re-fit and recenter on every page load instead. No X11 sequence dance and no
// WebKitGTK min_size workaround are needed — WebView2 honors set_size directly.
#[cfg(target_os = "windows")]
#[tauri::command]
fn fit_window_to_monitor_windows(width: f64, height: f64, window: tauri::Window) -> Result<(), String> {
    use tauri::{LogicalPosition, LogicalSize};

    eprintln!("[fit_window_to_monitor_windows] enter: requested={}x{}", width, height);

    if keep_user_window_state(
        window.is_maximized().unwrap_or(false),
        window.is_fullscreen().unwrap_or(false),
    ) {
        eprintln!("[fit_window_to_monitor_windows] maximized or fullscreen: left as it is");
        return Ok(());
    }

    let monitor = window
        .current_monitor()
        .map_err(|e| format!("Failed to get monitor: {}", e))?
        .ok_or_else(|| "No current monitor".to_string())?;

    let scale = window
        .scale_factor()
        .map_err(|e| format!("Failed to get scale: {}", e))?;
    let monitor_size = monitor.size().to_logical::<f64>(scale);
    let monitor_pos = monitor.position().to_logical::<f64>(scale);

    let target_w = width.min(monitor_size.width).max(800.0);
    let target_h = height.min(monitor_size.height).max(600.0);

    window
        .set_size(LogicalSize::new(target_w, target_h))
        .map_err(|e| format!("Failed to resize window: {}", e))?;

    let window_outer = window
        .outer_size()
        .map_err(|e| format!("Failed to get window size: {}", e))?
        .to_logical::<f64>(scale);

    let center_x = monitor_pos.x + (monitor_size.width - window_outer.width) / 2.0;
    let center_y = monitor_pos.y + (monitor_size.height - window_outer.height) / 2.0;

    window
        .set_position(LogicalPosition::new(center_x, center_y))
        .map_err(|e| format!("Failed to position window: {}", e))?;

    eprintln!(
        "[fit_window_to_monitor_windows] done: outer={}x{}, pos=({}, {})",
        window_outer.width, window_outer.height, center_x, center_y
    );
    Ok(())
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
fn fit_window_to_monitor_windows(_width: f64, _height: f64, _window: tauri::Window) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
async fn get_category_tree_with_lang(
    lang_code: String,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.get_category_tree(user_id, &lang_code).await?)
}

#[tauri::command]
async fn get_category_tree_all_with_lang(
    lang_code: String,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.get_category_tree_all(user_id, &lang_code).await?)
}

#[tauri::command]
async fn enable_category2(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.enable_category2(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
async fn enable_category3(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.enable_category3(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
async fn add_category2(
    category1_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.add_category2(user_id, &category1_code, &name_ja, &name_en).await?)
}

#[tauri::command]
async fn add_category3(
    category1_code: String,
    category2_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.add_category3(user_id, &category1_code, &category2_code, &name_ja, &name_en).await?)
}

#[tauri::command]
async fn get_category2_for_edit(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<services::category::CategoryForEdit, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.get_category2_for_edit(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
async fn get_category3_for_edit(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<services::category::CategoryForEdit, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.get_category3_for_edit(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
async fn update_category2(
    category1_code: String,
    category2_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.update_category2_i18n(user_id, &category1_code, &category2_code, &name_ja, &name_en).await?)
}

#[tauri::command]
async fn update_category3(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    name_ja: String,
    name_en: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.update_category3_i18n(user_id, &category1_code, &category2_code, &category3_code, &name_ja, &name_en).await?)
}

#[tauri::command]
async fn move_category2_up(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.move_category2_up(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
async fn move_category2_down(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.move_category2_down(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
async fn move_category3_up(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.move_category3_up(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
async fn move_category3_down(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.move_category3_down(user_id, &category1_code, &category2_code, &category3_code).await?)
}

#[tauri::command]
async fn disable_category2(
    category1_code: String,
    category2_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.disable_category2(user_id, &category1_code, &category2_code).await?)
}

#[tauri::command]
async fn disable_category3(
    category1_code: String,
    category2_code: String,
    category3_code: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let category = state.category.lock().await;
    Ok(category.disable_category3(user_id, &category1_code, &category2_code, &category3_code).await?)
}

// ============================================================================
// Transaction Management Commands
// ============================================================================

#[tauri::command]
async fn get_transactions(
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
    let transaction = state.transaction.lock().await;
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
async fn delete_transaction(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let transaction = state.transaction.lock().await;
    Ok(transaction.delete_transaction(user_id, transaction_id).await?)
}

/// Cancel an actual expense as a whole: the app creates the refund (an income
/// of the same total, into the account the expense was paid from, dated
/// `refund_date` "YYYY-MM-DD HH:MM:SS") and pairs the two, so both drop out
/// of every aggregation. Returns the refund's transaction id.
#[tauri::command]
async fn cancel_transaction(
    transaction_id: i64,
    refund_date: String,
    state: tauri::State<'_, AppState>
) -> Result<i64, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let transaction = state.transaction.lock().await;
    Ok(transaction.cancel_transaction(user_id, transaction_id, &refund_date).await?)
}

// ============================================================================
// Account Management Commands
// ============================================================================

#[tauri::command]
async fn get_account_templates(
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::account::AccountTemplate>, api_error::ApiError> {
    let db = &state.db;
    services::account::get_account_templates(db.pool()).await
}

/// Compute the running balance of every active account for the current
/// session user, summed across all actualised transactions up to (and
/// including) `as_of_date`. Used by the dashboard's "Account Balances"
/// panel to give the user a number they can reconcile chart totals
/// against.
#[tauri::command]
async fn get_account_balances_as_of(
    as_of_date: String,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<services::account::AccountBalance>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::account::get_account_balances_as_of(db.pool(), user_id, &as_of_date).await
}

#[tauri::command]
async fn get_accounts(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::account::Account>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

    // Everyone, the admin included, sees only their own accounts
    // (latent-audit M4).
    services::account::get_accounts(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
async fn add_account(
    account_code: String,
    account_name: String,
    template_code: String,
    initial_balance: i64,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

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
async fn update_account(
    account_code: String,
    account_name: String,
    template_code: String,
    initial_balance: i64,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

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
async fn delete_account(
    account_code: String,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

    services::account::delete_account(db.pool(), user_id, &account_code).await
}

// ============================================================================
// Shop Management Commands
// ============================================================================

#[tauri::command]
async fn get_shops(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::shop::Shop>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::shop::get_shops(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
async fn add_shop(
    shop_name: String,
    memo: Option<String>,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

    let request = services::shop::AddShopRequest {
        shop_name,
        memo,
        is_disabled,
    };

    services::shop::add_shop(db.pool(), user_id, request).await
}

#[tauri::command]
async fn update_shop(
    shop_id: i64,
    shop_name: String,
    memo: Option<String>,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

    let request = services::shop::UpdateShopRequest {
        shop_name,
        memo,
        display_order,
        is_disabled,
    };

    services::shop::update_shop(db.pool(), user_id, shop_id, request).await
}

#[tauri::command]
async fn delete_shop(
    shop_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::shop::delete_shop(db.pool(), user_id, shop_id).await
}

// ============================================================================
// Manufacturer Management Commands
// ============================================================================

#[tauri::command]
async fn get_manufacturers(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::manufacturer::Manufacturer>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::manufacturer::get_manufacturers(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
async fn add_manufacturer(
    manufacturer_name: String,
    memo: Option<String>,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

    let request = services::manufacturer::AddManufacturerRequest {
        manufacturer_name,
        memo,
        is_disabled,
    };

    services::manufacturer::add_manufacturer(db.pool(), user_id, request).await
}

#[tauri::command]
async fn update_manufacturer(
    manufacturer_id: i64,
    manufacturer_name: String,
    memo: Option<String>,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

    let request = services::manufacturer::UpdateManufacturerRequest {
        manufacturer_name,
        memo,
        display_order,
        is_disabled,
    };

    services::manufacturer::update_manufacturer(db.pool(), user_id, manufacturer_id, request).await
}

#[tauri::command]
async fn delete_manufacturer(
    manufacturer_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::manufacturer::delete_manufacturer(db.pool(), user_id, manufacturer_id).await
}

// ============================================================================
// Product Management Commands
// ============================================================================

#[tauri::command]
async fn get_products(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::product::Product>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::product::get_products(db.pool(), user_id, include_disabled).await
}

#[tauri::command]
async fn add_product(
    product_name: String,
    manufacturer_id: Option<i64>,
    memo: Option<String>,
    is_disabled: Option<i64>,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

    let request = services::product::AddProductRequest {
        product_name,
        manufacturer_id,
        memo,
        is_disabled,
    };

    services::product::add_product(db.pool(), user_id, request).await
}

#[tauri::command]
async fn update_product(
    product_id: i64,
    product_name: String,
    manufacturer_id: Option<i64>,
    memo: Option<String>,
    display_order: i64,
    is_disabled: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;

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
async fn delete_product(
    product_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<String, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::product::delete_product(db.pool(), user_id, product_id).await
}

/// Product suggestions for the detail item-name field. The categories of the
/// detail being entered are optional and only affect the ranking.
#[tauri::command]
async fn search_products_by_name(
    query: String,
    category1_code: Option<String>,
    category2_code: Option<String>,
    category3_code: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::product::Product>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    let category = services::product::SuggestCategory {
        category1_code,
        category2_code,
        category3_code,
    };
    services::product::suggest_products(db.pool(), user_id, &query, &category).await
}

// ============================================================================
// Transaction Management Commands
// ============================================================================

#[tauri::command]
async fn save_transaction_header(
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
    let transaction = state.transaction.lock().await;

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
async fn get_transaction_header(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    let transaction = state.transaction.lock().await;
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
async fn select_transaction_headers(
    transaction_ids: Vec<i64>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::transaction::TransactionHeader>, api_error::ApiError> {
    let transaction = state.transaction.lock().await;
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
async fn update_transaction_header(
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
    let transaction = state.transaction.lock().await;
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
async fn confirm_scheduled_transaction(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let transaction = state.transaction.lock().await;
    Ok(transaction.confirm_scheduled_transaction(user_id, transaction_id).await?)
}

// ============================================================================
// Transaction Detail Management Commands
// ============================================================================

#[tauri::command]
async fn get_transaction_header_with_info(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<services::transaction::TransactionHeaderWithInfo, api_error::ApiError> {
    let transaction = state.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction.get_transaction_header_with_info(user_id, transaction_id).await?)
}

#[tauri::command]
async fn get_transaction_details(
    transaction_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::transaction::TransactionDetailWithInfo>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let lang = state.settings.lock().await.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());
    let transaction = state.transaction.lock().await;

    Ok(transaction.get_transaction_details(user_id, transaction_id, &lang).await?)
}

#[tauri::command]
async fn add_transaction_detail(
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
    let transaction = state.transaction.lock().await;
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
async fn update_transaction_detail(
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
    let transaction = state.transaction.lock().await;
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
async fn delete_transaction_detail(
    detail_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let transaction = state.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction.delete_transaction_detail(user_id, detail_id).await?)
}

/// Compute the TOTAL_AMOUNT a transaction header *should* have based on its
/// current details and saved tax rounding setting. The frontend uses this
/// after a detail edit (or a tax-setting change) to decide whether to prompt
/// the user before overwriting the cached header total. Returns `null` for a
/// header without details (nothing to recommend).
#[tauri::command]
async fn compute_recommended_transaction_total(
    transaction_id: i64,
    state: tauri::State<'_, AppState>,
) -> Result<Option<i64>, api_error::ApiError> {
    let transaction = state.transaction.lock().await;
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
async fn update_transaction_header_total(
    transaction_id: i64,
    total_amount: i64,
    state: tauri::State<'_, AppState>,
) -> Result<(), api_error::ApiError> {
    let transaction = state.transaction.lock().await;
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
async fn recalculate_all_transaction_totals(
    state: tauri::State<'_, AppState>,
) -> Result<services::transaction::RecalcSummary, api_error::ApiError> {
    let transaction = state.transaction.lock().await;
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
async fn restore_totals_from_backup(
    backup_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<services::transaction::RestoreSummary, api_error::ApiError> {
    let transaction = state.transaction.lock().await;
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;

    Ok(transaction
        .restore_totals_from_backup(user_id, &backup_path)
        .await?)
}

// =============================================================================
// Aggregation Commands
// =============================================================================

// =============================================================================
// Aggregation Commands
// =============================================================================

// Helper function to parse group_by string
fn parse_group_by(group_by: &str) -> Result<services::aggregation::GroupBy, String> {
    match group_by {
        "category1" => Ok(services::aggregation::GroupBy::Category1),
        "category2" => Ok(services::aggregation::GroupBy::Category2),
        "category3" => Ok(services::aggregation::GroupBy::Category3),
        "account" => Ok(services::aggregation::GroupBy::Account),
        "shop" => Ok(services::aggregation::GroupBy::Shop),
        "product" => Ok(services::aggregation::GroupBy::Product),
        "date" => Ok(services::aggregation::GroupBy::Date),
        _ => Err(format!("Invalid group_by value: {}", group_by)),
    }
}

#[tauri::command]
async fn get_monthly_aggregation(
    year: i32,
    month: u32,
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    let (month_start_day, _, _, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;

    let (start, end) =
        monthly_bounds_with_shift_for(db.pool(), user_id, year, month, month_start_day, month_shift)
            .await?;

    services::aggregation::execute_period_aggregation(
        db.pool(),
        user_id,
        start,
        end,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn get_daily_aggregation(
    date: String, // Format: "YYYY-MM-DD"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse date string
    let date = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid date format: {}", e))?;

    services::aggregation::execute_daily_aggregation(
        db.pool(),
        user_id,
        date,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn get_period_aggregation(
    start_date: String, // Format: "YYYY-MM-DD"
    end_date: String, // Format: "YYYY-MM-DD"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse dates
    let start = chrono::NaiveDate::parse_from_str(&start_date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid start date format: {}", e))?;
    let end = chrono::NaiveDate::parse_from_str(&end_date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid end date format: {}", e))?;

    services::aggregation::execute_period_aggregation(
        db.pool(),
        user_id,
        start,
        end,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn get_weekly_aggregation(
    year: i32,
    week: u32,
    week_start: String, // "sunday" or "monday"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse week_start
    let week_start_enum = match week_start.as_str() {
        "sunday" => services::aggregation::WeekStart::Sunday,
        "monday" => services::aggregation::WeekStart::Monday,
        _ => return Err(format!("Invalid week_start value: {}", week_start)),
    };

    services::aggregation::execute_weekly_aggregation(
        db.pool(),
        user_id,
        year,
        week,
        week_start_enum,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn get_weekly_aggregation_by_date(
    reference_date: String, // Format: "YYYY-MM-DD"
    week_start: String, // "sunday" or "monday"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse reference date
    let date = chrono::NaiveDate::parse_from_str(&reference_date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid date format: {}", e))?;

    // Parse week_start
    let week_start_enum = match week_start.as_str() {
        "sunday" => services::aggregation::WeekStart::Sunday,
        "monday" => services::aggregation::WeekStart::Monday,
        _ => return Err(format!("Invalid week_start value: {}", week_start)),
    };

    services::aggregation::execute_weekly_aggregation_by_date(
        db.pool(),
        user_id,
        date,
        week_start_enum,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn get_yearly_aggregation(
    year: i32,
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    let (_, year_start_month, year_start_day, _) =
        fetch_period_settings(db.pool(), user_id).await?;

    services::aggregation::execute_yearly_aggregation(
        db.pool(),
        user_id,
        year,
        year_start_month,
        year_start_day,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn get_monthly_aggregation_by_category(
    year: i32,
    month: u32,
    group_by: String,
    category1_code: String,
    category2_code: Option<String>,
    category3_code: Option<String>,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let db = &state.db;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    // Parse group_by string to GroupBy enum
    let group_by_enum = match group_by.as_str() {
        "category1" => services::aggregation::GroupBy::Category1,
        "category2" => services::aggregation::GroupBy::Category2,
        "category3" => services::aggregation::GroupBy::Category3,
        "account" => services::aggregation::GroupBy::Account,
        "shop" => services::aggregation::GroupBy::Shop,
        "product" => services::aggregation::GroupBy::Product,
        "date" => services::aggregation::GroupBy::Date,
        _ => return Err(format!("Invalid group_by value: {}", group_by)),
    };

    // Build category filter based on provided codes
    let category_filter = match (category2_code, category3_code) {
        (Some(cat2), Some(cat3)) => {
            services::aggregation::CategoryFilter::Category3(category1_code, cat2, cat3)
        }
        (Some(cat2), None) => {
            services::aggregation::CategoryFilter::Category2(category1_code, cat2)
        }
        (None, _) => {
            services::aggregation::CategoryFilter::Category1(category1_code)
        }
    };

    let (month_start_day, _, _, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;

    let (start, end) =
        monthly_bounds_with_shift_for(db.pool(), user_id, year, month, month_start_day, month_shift)
            .await?;

    let mut request = services::aggregation::period_aggregation(user_id, start, end, group_by_enum)
        .map_err(|e| e.to_string())?;
    request.filter.category = Some(category_filter);
    request.filter.include_scheduled = include_scheduled.unwrap_or(false);

    services::aggregation::execute_aggregation(db.pool(), &request, &lang).await
}

// =============================================================================
// Recurring Scheduled Transactions Commands (v2.1.0)
// =============================================================================

#[tauri::command]
async fn create_recurring_rule(
    request: services::recurring::SaveRecurringRuleRequest,
    state: tauri::State<'_, AppState>,
) -> Result<services::recurring::CreateRecurringRuleResult, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let recurring = state.recurring.lock().await;
    Ok(recurring.create_rule_with_instances(user_id, request).await?)
}

/// Delete a recurring rule. `cascade = true` also removes every
/// IS_SCHEDULED=1 occurrence the rule had generated; `cascade = false`
/// keeps those occurrences but clears their `RULE_ID` reference.
#[tauri::command]
async fn delete_recurring_rule(
    rule_id: i64,
    cascade: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let recurring = state.recurring.lock().await;
    Ok(recurring.delete_rule(user_id, rule_id, cascade).await?)
}

/// List the recurring rules the current user has registered.
/// Each summary includes the count of currently-materialized occurrences,
/// so the UI can show "delete this rule and its N transactions" prompts.
#[tauri::command]
async fn list_recurring_rules(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<services::recurring::RecurringRuleSummary>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let recurring = state.recurring.lock().await;
    Ok(recurring.list_rules(user_id).await?)
}

/// The first and last date (`YYYY-MM-DD`) a recurring rule may cover right
/// now — the same bounds `create_recurring_rule` enforces (latent-audit M15 /
/// M18). The recurring screen uses them for its date pickers and messages.
#[tauri::command]
async fn get_recurring_period_limits(
    state: tauri::State<'_, AppState>,
) -> Result<serde_json::Value, api_error::ApiError> {
    get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let recurring = state.recurring.lock().await;
    let (first, last) = recurring.period_limits().await?;
    Ok(serde_json::json!({
        "first": first.format("%Y-%m-%d").to_string(),
        "last": last.format("%Y-%m-%d").to_string(),
    }))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            login_user,
            register_admin,
            register_user,
            check_needs_setup,
            check_needs_user_setup,
            handle_quit,
            get_current_session_user,
            is_session_authenticated,
            set_session_source_screen,
            get_session_source_screen,
            clear_session_source_screen,
            set_session_category1_code,
            get_session_category1_code,
            clear_session_category1_code,
            set_session_modal_state,
            get_session_modal_state,
            clear_session_modal_state,
            clear_session,
            test_db_connection,
            validate_password_frontend,
            validate_passwords_frontend,
            list_users,
            get_user,
            create_general_user,
            update_general_user_info,
            update_general_user_with_reencryption,
            reset_general_user_password,
            update_admin_user_info,
            update_admin_user_with_reencryption,
            delete_general_user_info,
            list_encrypted_fields,
            register_encrypted_field,
            set_language,
            get_language,
            get_i18n_resource,
            get_i18n_resources_by_category,
            get_translations,
            get_user_settings,
            update_user_settings,
            get_user_period_settings,
            update_user_period_settings,
            get_monthly_period_bounds,
            get_available_languages,
            get_language_names,
            set_font_size,
            get_font_size,
            center_window,
            fit_window_to_monitor,
            fit_window_to_monitor_windows,
            deactivate_fcitx_ime,
            get_category_tree_with_lang,
            get_category_tree_all_with_lang,
            enable_category2,
            enable_category3,
            add_category2,
            add_category3,
            get_category2_for_edit,
            get_category3_for_edit,
            update_category2,
            update_category3,
            move_category2_up,
            move_category2_down,
            move_category3_up,
            move_category3_down,
            disable_category2,
            disable_category3,
            get_transactions,
            delete_transaction,
            cancel_transaction,
            get_account_templates,
            get_accounts,
            get_account_balances_as_of,
            add_account,
            update_account,
            delete_account,
            get_shops,
            add_shop,
            update_shop,
            delete_shop,
            get_manufacturers,
            add_manufacturer,
            update_manufacturer,
            delete_manufacturer,
            get_products,
            add_product,
            update_product,
            delete_product,
            search_products_by_name,
            save_transaction_header,
            get_transaction_header,
            select_transaction_headers,
            update_transaction_header,
            confirm_scheduled_transaction,
            get_transaction_header_with_info,
            get_transaction_details,
            add_transaction_detail,
            update_transaction_detail,
            delete_transaction_detail,
            compute_recommended_transaction_total,
            update_transaction_header_total,
            recalculate_all_transaction_totals,
            restore_totals_from_backup,
            get_monthly_aggregation,
            get_daily_aggregation,
            get_period_aggregation,
            get_weekly_aggregation,
            get_weekly_aggregation_by_date,
            get_yearly_aggregation,
            get_monthly_aggregation_by_category,
            create_recurring_rule,
            get_recurring_period_limits,
            delete_recurring_rule,
            list_recurring_rules
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Initialize database
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| format!("Failed to create Tokio runtime: {}", e))?;
            let (db, auth, user_mgmt, encryption, settings, i18n, category, transaction, recurring) = rt.block_on(async {
                let database = Database::new().await
                    .map_err(|e| format!("Failed to connect to database: {}", e))?;
                database.initialize().await
                    .map_err(|e| format!("Failed to initialize database: {}", e))?;

                // Run transaction-related table migrations
                database.migrate_transactions().await
                    .map_err(|e| format!("Failed to migrate transaction tables: {}", e))?;

                // Run v2.1.0 recurring scheduled transactions migrations
                database.migrate_recurring().await
                    .map_err(|e| format!("Failed to migrate recurring tables: {}", e))?;

                // Run v2.3.0 aggregation period customization migrations
                database.migrate_period_customization().await
                    .map_err(|e| format!("Failed to migrate period customization columns: {}", e))?;

                // Run v2.4.0 monthly period start day holiday shift migrations
                database.migrate_period_holiday_shift().await
                    .map_err(|e| format!("Failed to migrate period holiday shift column: {}", e))?;

                // Fable-5 review #15 — add ENCRYPTION_SALT to USERS and
                // backfill legacy rows with per-user random salts.
                database.migrate_encryption_salt().await
                    .map_err(|e| format!("Failed to migrate encryption salt column: {}", e))?;

                // PR15 (Fable-5 #20) — dedupe SHOPS and add UNIQUE(USER_ID,
                // SHOP_NAME). No-op after the first successful run and on
                // fresh installs (they get the inline UNIQUE via dbaccess.sql).
                database.migrate_shops_unique().await
                    .map_err(|e| format!("Failed to migrate SHOPS unique constraint: {}", e))?;

                // Fable-5 review #11 — SHOPS FK to USERS was missing
                // ON DELETE CASCADE, so deleting a user with SHOPS rows
                // failed and rolled back. Recreate the table with the
                // sibling-matching cascade. No-op after the first run.
                database.migrate_shops_user_id_cascade().await
                    .map_err(|e| format!("Failed to migrate SHOPS FK cascade: {}", e))?;

                // Latent-audit M3 — sweep category rows left behind by
                // user deletes before the fix. No-op once none remain.
                database.cleanup_orphan_user_categories().await
                    .map_err(|e| format!("Failed to clean up orphan user categories: {}", e))?;

                let auth_service = AuthService::new(database.pool().clone());
                let user_mgmt_service = UserManagementService::new(database.pool().clone());
                let encryption_service = EncryptionService::new(database.pool().clone());
                let settings_manager = SettingsManager::new()
                    .map_err(|e| format!("Failed to initialize settings: {}", e))?;
                let i18n_service = I18nService::new(database.pool().clone());
                let category_service = CategoryService::new(database.pool().clone());
                let transaction_service = TransactionService::new(database.pool().clone());
                let recurring_service = RecurringService::new(database.pool().clone());

                Ok::<_, String>((database, auth_service, user_mgmt_service, encryption_service, settings_manager, i18n_service, category_service, transaction_service, recurring_service))
            })?;

            app.manage(AppState {
                db: Arc::new(db),
                auth: Arc::new(Mutex::new(auth)),
                user_mgmt: Arc::new(Mutex::new(user_mgmt)),
                encryption: Arc::new(Mutex::new(encryption)),
                settings: Arc::new(Mutex::new(settings)),
                i18n: Arc::new(Mutex::new(i18n)),
                category: Arc::new(Mutex::new(category)),
                transaction: Arc::new(Mutex::new(transaction)),
                recurring: Arc::new(Mutex::new(recurring)),
                session: Arc::new(SessionState::new()),
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod rename_without_password_tests {
    use super::*;

    #[test]
    fn should_refuse_when_a_user_renames_themselves_without_a_password() {
        assert!(check_rename_without_password(2, false, 2).is_err());
    }

    #[test]
    fn should_refuse_when_an_administrator_renames_themselves_without_a_password() {
        assert!(check_rename_without_password(1, true, 1).is_err());
    }

    #[test]
    fn should_allow_when_an_administrator_renames_another_user() {
        assert!(check_rename_without_password(1, true, 2).is_ok());
    }

    #[test]
    fn should_refuse_when_a_general_user_renames_another_user() {
        assert!(check_rename_without_password(2, false, 3).is_err());
    }
}

#[cfg(test)]
mod settings_validation_tests {
    use super::*;

    #[test]
    fn normalize_language_accepts_names_and_codes() {
        assert_eq!(normalize_language("en").unwrap(), LANG_ENGLISH);
        assert_eq!(normalize_language("English").unwrap(), LANG_ENGLISH);
        assert_eq!(normalize_language("ja").unwrap(), LANG_JAPANESE);
        assert_eq!(normalize_language("日本語").unwrap(), LANG_JAPANESE);
        assert_eq!(normalize_language("Japanese").unwrap(), LANG_JAPANESE);
    }

    #[test]
    fn normalize_language_rejects_unknown_values() {
        assert!(normalize_language("fr").is_err());
        assert!(normalize_language("").is_err());
    }

    #[test]
    fn normalize_font_size_accepts_keywords_and_percentages() {
        assert_eq!(normalize_font_size(FONT_SIZE_SMALL).unwrap(), FONT_SIZE_SMALL);
        assert_eq!(normalize_font_size(FONT_SIZE_MEDIUM).unwrap(), FONT_SIZE_MEDIUM);
        assert_eq!(normalize_font_size(FONT_SIZE_LARGE).unwrap(), FONT_SIZE_LARGE);
        assert_eq!(normalize_font_size("50").unwrap(), "50");
        assert_eq!(normalize_font_size("200").unwrap(), "200");
    }

    #[test]
    fn normalize_font_size_rejects_out_of_range_and_garbage() {
        assert!(normalize_font_size("49").is_err());
        assert!(normalize_font_size("201").is_err());
        assert!(normalize_font_size("huge").is_err());
        assert!(normalize_font_size("").is_err());
    }

    // Regression pins for PR6 / Fable-5 #22. `monthly_bounds_with_shift_for`
    // used to hand an unvalidated `month` down to
    // `services::period::monthly_period_bounds`, whose `.expect("end_of_month:
    // year/month must be valid")` panicked the backend thread on `month == 13`.
    // A dummy in-memory pool is enough because the guard short-circuits before
    // any query runs.
    #[tokio::test]
    async fn monthly_bounds_with_shift_rejects_out_of_range_month() {
        let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();
        for bad_month in [0u32, 13, 100] {
            let result = monthly_bounds_with_shift_for(
                &pool,
                /*user_id*/ 1,
                2026,
                bad_month,
                /*start_day*/ 1,
                services::holiday::HolidayShift::None,
            )
            .await;
            assert!(
                result.is_err(),
                "month={} must be rejected before period::end_of_month runs",
                bad_month
            );
            let msg = result.unwrap_err();
            assert!(
                msg.contains(&bad_month.to_string()),
                "error must name the offending month: {}",
                msg
            );
        }
    }

    #[tokio::test]
    async fn monthly_bounds_with_shift_accepts_boundary_months() {
        let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();
        for good_month in [1u32, 12] {
            let result = monthly_bounds_with_shift_for(
                &pool,
                1,
                2026,
                good_month,
                1,
                services::holiday::HolidayShift::None,
            )
            .await;
            assert!(
                result.is_ok(),
                "month={} boundary must still be accepted: {:?}",
                good_month,
                result.err()
            );
        }
    }
}

#[cfg(test)]
mod csp_tests {
    // latent-audit L32: the CSP allowed every inline script ('unsafe-inline')
    // only because of the importmap in each page. Tauri adds a sha256 hash of
    // each inline <script> (importmap included) to script-src when it embeds
    // the pages, so the importmap runs without it.

    fn script_src() -> String {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json"))
            .expect("tauri.conf.json should be valid JSON");
        let csp = conf["app"]["security"]["csp"]
            .as_str()
            .expect("app.security.csp should be a string");
        csp.split(';')
            .map(str::trim)
            .find(|d| d.starts_with("script-src "))
            .expect("the CSP should have a script-src directive")
            .to_string()
    }

    #[test]
    fn should_not_allow_every_inline_script_when_the_csp_is_read() {
        let directive = script_src();
        assert!(
            !directive.contains("'unsafe-inline'"),
            "script-src must not contain 'unsafe-inline': {directive}"
        );
        assert!(directive.contains("'self'"), "script-src must keep 'self': {directive}");
    }

    // Tauri hashes <script> elements only. An inline event handler attribute
    // (onclick="...") would be blocked once 'unsafe-inline' is gone.
    #[test]
    fn should_have_no_inline_event_handler_when_the_pages_are_read() {
        let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res");
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&res).expect("res/ should be readable") {
            let path = entry.expect("res/ entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("html") {
                continue;
            }
            let html = std::fs::read_to_string(&path).expect("page should be readable");
            found.extend(
                inline_event_handlers(&html)
                    .into_iter()
                    .map(|h| format!("{}: {}", path.display(), h)),
            );
        }
        assert!(found.is_empty(), "inline event handlers: {found:?}");
    }

    /// `on<name>=` attributes in `html`. An attribute may follow any ASCII
    /// whitespace (space, tab, newline), not only a space.
    fn inline_event_handlers(html: &str) -> Vec<String> {
        let lower = html.to_ascii_lowercase();
        let bytes = lower.as_bytes();
        let mut found = Vec::new();
        for (pos, _) in lower.match_indices("on") {
            if pos == 0 || !bytes[pos - 1].is_ascii_whitespace() {
                continue;
            }
            let rest = &lower[pos + 2..];
            let name_len = rest.bytes().take_while(u8::is_ascii_lowercase).count();
            if name_len > 0 && rest[name_len..].trim_start().starts_with('=') {
                found.push(lower[pos..pos + 2 + name_len].to_string());
            }
        }
        found
    }

    #[test]
    fn should_find_an_inline_event_handler_when_any_whitespace_comes_before_it() {
        assert_eq!(inline_event_handlers(r#"<button onclick="save()">"#), ["onclick"]);
        assert_eq!(inline_event_handlers("<button\nonclick=\"save()\">"), ["onclick"]);
        assert_eq!(inline_event_handlers("<body\tONLOAD = \"init()\">"), ["onload"]);
        assert!(inline_event_handlers(r#"<p class="icon">Phone on desk</p>"#).is_empty());
    }
}

#[cfg(test)]
mod window_state_tests {
    use super::keep_user_window_state;

    // The window fit runs on every page load. It used to unmaximize the
    // window first, so a maximized window dropped back to its default size
    // on every screen change.
    #[test]
    fn should_leave_the_window_alone_when_it_is_maximized_or_fullscreen() {
        assert!(keep_user_window_state(true, false));
        assert!(keep_user_window_state(false, true));
        assert!(keep_user_window_state(true, true));
    }

    #[test]
    fn should_fit_the_window_when_it_is_neither_maximized_nor_fullscreen() {
        assert!(!keep_user_window_state(false, false));
    }
}

#[cfg(test)]
mod capability_tests {
    // Devin security review #1: `core:default` let the webview call the
    // core window / tray / image / menu / path / event APIs, which the app
    // does not use. Injected script could, for example, write a tray icon
    // PNG into any folder. The pages only call the app's own commands,
    // which need no capability, so the main window gets no permissions.

    fn capability() -> serde_json::Value {
        serde_json::from_str(include_str!("../capabilities/default.json"))
            .expect("capabilities/default.json should be valid JSON")
    }

    #[test]
    fn should_grant_no_core_permission_when_the_main_window_capability_is_read() {
        let cap = capability();
        let permissions = cap["permissions"]
            .as_array()
            .expect("permissions should be an array");
        assert!(
            permissions.is_empty(),
            "the main window needs no permissions; found {:?}",
            permissions
        );
        assert_eq!(cap["windows"], serde_json::json!(["main"]));
    }
}

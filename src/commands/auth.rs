use std::sync::Arc;
use crate::AppState;
use crate::api_error;
use crate::user_database;
use crate::services;
use crate::sql_queries;
use crate::validation::validate_password;
use crate::validation::validate_password_confirmation;
use super::{close_user_database, get_session_user};
use crate::types::auth::{AdminRegistration, LoginResponse};

#[tauri::command]
pub async fn login_user(
    username: String,
    password: String,
    state: tauri::State<'_, AppState>
) -> Result<LoginResponse, api_error::ApiError> {
    // Every login attempt starts from a clean session so no user or
    // side-trip state from a previous login can leak into the new one
    state.session.clear_all();
    close_user_database(&state).await;

    let auth = state.auth.lock().await;

    // PR14 (Fable-5 #21): `Ok(None)` (wrong username/password) and
    // `Err(AuthError::…)` (DB / crypto failure) each map to a
    // distinct ApiError code so the frontend can render a localised
    // message per outcome instead of appending the English `err`
    // string to a Japanese label.
    match auth.authenticate_user(&username, &password).await? {
        Some(user) => {
            // Upgrading from the single-database version: the user's rows
            // move to their own database at this first login.
            let recovery_code = auth.prepare_user_database(&user, &password).await?;

            // The password also unwraps the key of the user's own
            // database, which stays open until logout.
            let user_database = user_database::open_user_database(
                state.db.pool(),
                auth.user_db_dir(),
                user.user_id,
                &password,
            )
            .await
            .map_err(services::auth::AuthError::from)?;
            *state.user_database.write().await = Some(Arc::new(user_database));
            let admin_secret_key = user_database::open_admin_secret_key(
                state.db.pool(),
                user.user_id,
                &password,
            )
            .await
            .map_err(services::auth::AuthError::from)?;
            *state.admin_secret_key.lock().await = admin_secret_key;
            let password_reset_dt = services::key_store::get_user_database_key(state.db.pool(), user.user_id)
                .await?
                .and_then(|stored| stored.password_reset_dt);

            let session_user = services::session::User {
                user_id: user.user_id,
                name: user.name.clone(),
                role: user.role,
            };
            state.session.set_user(session_user.clone());
            Ok(LoginResponse {
                user: session_user,
                password_reset_dt,
                recovery_code: recovery_code.map(|code| code.to_string()),
            })
        }
        None => Err(api_error::ApiError::auth_invalid_credentials()),
    }
}

#[tauri::command]
pub async fn register_admin(
    username: String,
    password: String,
    state: tauri::State<'_, AppState>
) -> Result<AdminRegistration, api_error::ApiError> {
    validate_password(&password).map_err(api_error::ApiError::validation)?;

    let auth = state.auth.lock().await;

    // Admin registration is only allowed during first-run setup.
    if auth.has_users().await? {
        return Err(api_error::ApiError::auth_setup_completed(
            "Setup already completed. Admin registration is disabled.",
        ));
    }

    let recovery_code = auth.register_admin_user(&username, &password).await?;
    Ok(AdminRegistration { recovery_code: recovery_code.to_string() })
}

#[tauri::command]
pub async fn register_user(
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
pub async fn check_needs_setup(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let auth = state.auth.lock().await;
    
    match auth.has_users().await {
        Ok(has_users) => Ok(!has_users),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

/// True when first-run setup would start although user database files
/// exist: the common database is missing and should be restored.
#[tauri::command]
pub async fn check_common_database_missing(state: tauri::State<'_, AppState>) -> Result<bool, api_error::ApiError> {
    let auth = state.auth.lock().await;
    Ok(auth.is_common_database_missing().await?)
}

#[tauri::command]
pub async fn check_needs_user_setup(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let auth = state.auth.lock().await;
    
    match auth.has_general_users().await {
        Ok(has_general_users) => Ok(!has_general_users),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

#[tauri::command]
pub async fn test_db_connection(state: tauri::State<'_, AppState>) -> Result<String, String> {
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
pub fn validate_password_frontend(password: String) -> Result<(), String> {
    validate_password(&password)
}

#[tauri::command]
pub fn validate_passwords_frontend(password: String, password_confirm: String) -> Result<(), String> {
    validate_password(&password)?;
    validate_password_confirmation(&password, &password_confirm)?;
    Ok(())
}

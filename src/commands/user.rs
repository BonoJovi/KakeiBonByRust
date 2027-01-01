use crate::AppState;
use crate::api_error;
use crate::consts;
use crate::validation::validate_password;
use super::{get_session_user_id, get_session_user, require_admin_session};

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
pub async fn list_users(state: tauri::State<'_, AppState>) -> Result<Vec<serde_json::Value>, api_error::ApiError> {
    let session_user = get_session_user(&state).map_err(api_error::ApiError::validation)?;
    let is_admin = session_user.role == consts::ROLE_ADMIN;
    let user_management = state.user_management.lock().await;

    let users = user_management.list_users().await?;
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
pub async fn get_user(
    user_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<serde_json::Value, api_error::ApiError> {
    // Admins may query any user; other sessions only themselves
    let session_user = get_session_user(&state).map_err(api_error::ApiError::validation)?;
    if session_user.role != consts::ROLE_ADMIN && session_user.user_id != user_id {
        return Err(api_error::ApiError::validation("Administrator privileges are required for this operation."));
    }

    let user_management = state.user_management.lock().await;
    let user = user_management.get_user(user_id).await?;
    Ok(serde_json::json!({
        "user_id": user.user_id,
        "name": user.name,
        "role": user.role,
        "entry_dt": user.entry_dt,
        "update_dt": user.update_dt,
    }))
}

#[tauri::command]
pub async fn create_general_user(
    username: String,
    password: String,
    state: tauri::State<'_, AppState>
) -> Result<i64, api_error::ApiError> {
    require_admin_session(&state).map_err(api_error::ApiError::validation)?;
    validate_password(&password).map_err(api_error::ApiError::validation)?;

    let user_management = state.user_management.lock().await;

    // register_general_user creates the user, its unspecified master data
    // and its default categories in one transaction (latent-audit L26).
    let user_id = user_management.register_general_user(&username, &password).await?;
    Ok(user_id)
}

#[tauri::command]
pub async fn update_general_user_info(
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

    let user_management = state.user_management.lock().await;
    user_management.update_general_user(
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
pub async fn reset_general_user_password(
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

    let admin_secret_key = state.admin_secret_key.lock().await;
    let admin_secret_key = admin_secret_key.as_ref().ok_or_else(|| {
        api_error::ApiError::validation("Administrator privileges are required for this operation.")
    })?;
    let user_management = state.user_management.lock().await;
    user_management.reset_general_user_password(
        &session_user,
        admin_secret_key,
        user_id,
        &new_password,
        username.as_deref(),
    ).await?;
    Ok(())
}

/// The administrator forgot their password: set a new one with the
/// recovery code shown at setup. Used from the login screen, so there is
/// no session; a wrong name or code gives the same answer as a failed
/// login.
#[tauri::command]
pub async fn reset_admin_password_with_recovery_code(
    username: String,
    recovery_code: String,
    new_password: String,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    validate_password(&new_password).map_err(api_error::ApiError::validation)?;
    let user_management = state.user_management.lock().await;
    user_management.reset_admin_password_with_recovery_code(
        &username,
        &recovery_code,
        &new_password,
    ).await?;
    Ok(())
}

/// Every password reset by the administrator, newest first (administrator
/// only). The record cannot be changed or deleted.
#[tauri::command]
pub async fn list_password_reset_log(
    state: tauri::State<'_, AppState>
) -> Result<Vec<crate::services::key_store::PasswordResetLogEntry>, api_error::ApiError> {
    require_admin_session(&state).map_err(api_error::ApiError::validation)?;
    let user_management = state.user_management.lock().await;
    Ok(user_management.list_password_reset_log().await?)
}

#[tauri::command]
pub async fn update_general_user_with_reencryption(
    old_password: String,
    username: Option<String>,
    new_password: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    if let Some(ref password) = new_password {
        validate_password(password).map_err(api_error::ApiError::validation)?;
    }

    let user_management = state.user_management.lock().await;
    user_management.update_general_user_with_password(
        user_id,
        &old_password,
        username.as_deref(),
        new_password.as_deref()
    ).await?;
    Ok(())
}

#[tauri::command]
pub async fn update_admin_user_info(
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

    let user_management = state.user_management.lock().await;
    user_management.update_admin_user(
        user_id,
        username.as_deref(),
    ).await?;
    Ok(())
}

#[tauri::command]
pub async fn update_admin_user_with_reencryption(
    old_password: String,
    username: Option<String>,
    new_password: Option<String>,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    if let Some(ref password) = new_password {
        validate_password(password).map_err(api_error::ApiError::validation)?;
    }

    let user_management = state.user_management.lock().await;
    user_management.update_admin_user_with_password(
        user_id,
        &old_password,
        username.as_deref(),
        new_password.as_deref()
    ).await?;
    Ok(())
}

#[tauri::command]
pub async fn delete_general_user_info(
    user_id: i64,
    state: tauri::State<'_, AppState>
) -> Result<(), api_error::ApiError> {
    require_admin_session(&state).map_err(api_error::ApiError::validation)?;
    let user_management = state.user_management.lock().await;
    user_management.delete_general_user(user_id).await?;
    Ok(())
}

#[cfg(test)]
#[path = "unit_tests/user.rs"]
mod tests;

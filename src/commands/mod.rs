pub mod auth;
pub mod window;
pub mod session;
pub mod user;
pub mod encryption;
pub mod settings;
pub mod i18n;
pub mod period;
pub mod category;
pub mod transaction;
pub mod transaction_detail;
pub mod account;
pub mod shop;
pub mod manufacturer;
pub mod product;
pub mod aggregation;
pub mod recurring;

use crate::AppState;
use crate::consts;
use crate::services;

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

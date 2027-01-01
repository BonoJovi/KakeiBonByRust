use crate::AppState;
use crate::api_error;
use crate::services;
use super::{get_session_user_id, get_user_database};

#[tauri::command]
pub async fn create_recurring_rule(
    request: services::recurring::SaveRecurringRuleRequest,
    state: tauri::State<'_, AppState>,
) -> Result<services::recurring::CreateRecurringRuleResult, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let recurring = user_database.recurring.lock().await;
    Ok(recurring.create_rule_with_instances(user_id, request).await?)
}

/// Delete a recurring rule. `cascade = true` also removes every
/// IS_SCHEDULED=1 occurrence the rule had generated; `cascade = false`
/// keeps those occurrences but clears their `RULE_ID` reference.
#[tauri::command]
pub async fn delete_recurring_rule(
    rule_id: i64,
    cascade: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let recurring = user_database.recurring.lock().await;
    Ok(recurring.delete_rule(user_id, rule_id, cascade).await?)
}

/// List the recurring rules the current user has registered.
/// Each summary includes the count of currently-materialized occurrences,
/// so the UI can show "delete this rule and its N transactions" prompts.
#[tauri::command]
pub async fn list_recurring_rules(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<services::recurring::RecurringRuleSummary>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let recurring = user_database.recurring.lock().await;
    Ok(recurring.list_rules(user_id).await?)
}

/// The first and last date (`YYYY-MM-DD`) a recurring rule may cover right
/// now — the same bounds `create_recurring_rule` enforces (latent-audit M15 /
/// M18). The recurring screen uses them for its date pickers and messages.
#[tauri::command]
pub async fn get_recurring_period_limits(
    state: tauri::State<'_, AppState>,
) -> Result<serde_json::Value, api_error::ApiError> {
    get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let user_database = get_user_database(&state).await.map_err(api_error::ApiError::validation)?;
    let recurring = user_database.recurring.lock().await;
    let (first, last) = recurring.period_limits().await?;
    Ok(serde_json::json!({
        "first": first.format("%Y-%m-%d").to_string(),
        "last": last.format("%Y-%m-%d").to_string(),
    }))
}

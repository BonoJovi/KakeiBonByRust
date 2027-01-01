use crate::AppState;
use super::require_admin_session;

#[tauri::command]
pub async fn list_encrypted_fields(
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
pub async fn register_encrypted_field(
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

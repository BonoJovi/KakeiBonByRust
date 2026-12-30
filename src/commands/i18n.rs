use crate::AppState;
use crate::consts::{LANG_DEFAULT};

#[tauri::command]
pub async fn get_i18n_resource(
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
pub async fn get_i18n_resources_by_category(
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
pub async fn get_translations(
    language: String,
    state: tauri::State<'_, AppState>
) -> Result<std::collections::HashMap<String, String>, String> {
    let i18n = state.i18n.lock().await;
    
    i18n.get_all(&language)
        .await
        .map_err(|e| format!("Failed to get translations: {}", e))
}

#[tauri::command]
pub async fn get_available_languages(
    state: tauri::State<'_, AppState>
) -> Result<Vec<String>, String> {
    let i18n = state.i18n.lock().await;
    
    i18n.get_available_languages()
        .await
        .map_err(|e| format!("Failed to get available languages: {}", e))
}

#[tauri::command]
pub async fn get_language_names(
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

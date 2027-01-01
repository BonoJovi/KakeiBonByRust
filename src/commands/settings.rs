use crate::AppState;
use crate::consts::{LANG_ENGLISH, LANG_JAPANESE, LANG_DEFAULT, FONT_SIZE_SMALL, FONT_SIZE_MEDIUM, FONT_SIZE_LARGE, FONT_SIZE_DEFAULT};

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
pub async fn set_language(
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
pub async fn get_language(
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    let settings = state.settings.lock().await;
    
    match settings.get_string("language") {
        Ok(lang) => Ok(lang),
        Err(_) => Ok(LANG_DEFAULT.to_string()),
    }
}

#[tauri::command]
pub async fn get_user_settings(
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
pub async fn update_user_settings(
    settings: serde_json::Value,
    state: tauri::State<'_, AppState>
) -> Result<(), String> {
    let mut settings_manager = state.settings.lock().await;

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
        settings_manager.set(key, normalized)
            .map_err(|e| format!("Failed to set {}: {}", key, e))?;
    }

    // Persist to disk so the change survives an application restart
    settings_manager.save()
        .map_err(|e| format!("Failed to save settings: {}", e))?;

    Ok(())
}

#[tauri::command]
pub async fn set_font_size(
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
pub async fn get_font_size(
    state: tauri::State<'_, AppState>
) -> Result<String, String> {
    let settings = state.settings.lock().await;
    
    match settings.get_string("font_size") {
        Ok(size) => Ok(size),
        Err(_) => Ok(FONT_SIZE_DEFAULT.to_string()),
    }
}

#[cfg(test)]
#[path = "unit_tests/settings.rs"]
mod tests;

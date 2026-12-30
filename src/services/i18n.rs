use sqlx::sqlite::SqlitePool;
use std::collections::HashMap;
use crate::consts::LANG_DEFAULT;
use crate::sql_queries;

#[derive(Debug)]
pub enum I18nError {
    DatabaseError(sqlx::Error),
    ResourceNotFound(String),
}

impl std::fmt::Display for I18nError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            I18nError::DatabaseError(e) => write!(f, "Database error: {}", e),
            I18nError::ResourceNotFound(key) => write!(f, "Resource not found: {}", key),
        }
    }
}

impl std::error::Error for I18nError {}

impl From<sqlx::Error> for I18nError {
    fn from(err: sqlx::Error) -> Self {
        I18nError::DatabaseError(err)
    }
}

pub struct I18nService {
    pool: SqlitePool,
}

impl I18nService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Get a resource value by key and language code
    pub async fn get(&self, key: &str, lang_code: &str) -> Result<String, I18nError> {
        let result = sqlx::query_scalar::<_, String>(sql_queries::I18N_GET_RESOURCE)
            .bind(key)
            .bind(lang_code)
            .fetch_optional(&self.pool)
            .await?;

        match result {
            Some(value) => Ok(value),
            None => {
                // Fallback to default language
                let fallback = sqlx::query_scalar::<_, String>(sql_queries::I18N_GET_RESOURCE)
                    .bind(key)
                    .bind(LANG_DEFAULT)
                    .fetch_optional(&self.pool)
                    .await?;

                fallback.ok_or_else(|| I18nError::ResourceNotFound(key.to_string()))
            }
        }
    }
    
    /// Get a resource value with parameter substitution
    /// Example: get_with_params("msg.lang_changed", "ja", &["日本語"]) 
    /// -> "言語を日本語に変更しました。"
    pub async fn get_with_params(&self, key: &str, lang_code: &str, params: &[&str]) -> Result<String, I18nError> {
        let mut template = self.get(key, lang_code).await?;
        
        for (i, param) in params.iter().enumerate() {
            let placeholder = format!("{{{}}}", i);
            template = template.replace(&placeholder, param);
        }
        
        Ok(template)
    }
    
    /// Get all resources for a specific language
    pub async fn get_all(&self, lang_code: &str) -> Result<HashMap<String, String>, I18nError> {
        let rows = sqlx::query_as::<_, (String, String)>(sql_queries::I18N_GET_ALL)
            .bind(lang_code)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().collect())
    }

    /// Get resources by category
    pub async fn get_by_category(&self, lang_code: &str, category: &str) -> Result<HashMap<String, String>, I18nError> {
        let rows = sqlx::query_as::<_, (String, String)>(sql_queries::I18N_GET_BY_CATEGORY)
            .bind(lang_code)
            .bind(category)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().collect())
    }

    /// Get list of available languages
    pub async fn get_available_languages(&self) -> Result<Vec<String>, I18nError> {
        let rows = sqlx::query_scalar::<_, String>(sql_queries::I18N_GET_AVAILABLE_LANGUAGES)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows)
    }
}

#[cfg(test)]
#[path = "unit_tests/i18n.rs"]
mod tests;

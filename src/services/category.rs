use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use crate::api_error::ApiError;
use crate::{sql_queries, consts};
use crate::consts::CATEGORY_ENTITY_LABEL;
pub use crate::types::category::{CategoryError, Category1, CategoryForEdit};

impl std::fmt::Display for CategoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CategoryError::DatabaseError(e) => write!(f, "Database error: {}", e),
            CategoryError::DuplicateName(name) => write!(f, "Category name '{}' already exists", name),
            CategoryError::Validation(message) => write!(f, "{}", message),
            CategoryError::NotFound => write!(f, "Category not found"),
        }
    }
}

impl std::error::Error for CategoryError {}

impl From<sqlx::Error> for CategoryError {
    fn from(err: sqlx::Error) -> Self {
        CategoryError::DatabaseError(err)
    }
}

/// Map the domain-specific `CategoryError` onto the wire-level `ApiError`
/// so tauri command wrappers can `?`-propagate it into a structured
/// `{ code, message, entity? }` payload for the frontend classifier
/// (`res/js/master-crud.js::mapMasterErrorCode`). Kept as `From` (rather
/// than a bespoke `.map_err`) so wrapper bodies stay one-line — the
/// mapping happens implicitly at the `?` boundary. Matches the
/// `From<UserManagementError>` shape (PR #100).
///
/// Codes:
///   - `NotFound`            → `not_found` (entity="category")
///   - `DuplicateName(_)`    → `duplicate_name` (entity="category")
///   - `Validation(message)`     → `validation` (message preserved for logs)
///   - `DatabaseError(e)`    → `database`
impl From<CategoryError> for ApiError {
    fn from(err: CategoryError) -> Self {
        match err {
            CategoryError::NotFound => ApiError::not_found(CATEGORY_ENTITY_LABEL),
            CategoryError::DuplicateName(_) => ApiError::duplicate_name(CATEGORY_ENTITY_LABEL),
            CategoryError::Validation(message) => ApiError::validation(message),
            CategoryError::DatabaseError(e) => ApiError::database(e.to_string()),
        }
    }
}

/// Issue #37 Phase 2-3 — bounded-field length guard for category i18n
/// name columns (`CATEGORY*_I18N.*_NAME_I18N`). Counts characters, not
/// bytes, so Japanese input is not implicitly clipped to ~85 chars.
fn validate_i18n_name_length(name: &str, label: &str) -> Result<(), CategoryError> {
    crate::validation::validate_max_chars(label, name, consts::MAX_I18N_NAME_LEN)
        .map_err(CategoryError::Validation)
}

pub struct CategoryService {
    pool: SqlitePool,
}

/// First character of a CATEGORY1 code, used in generated CATEGORY2 codes
/// (`C2_<initial>_<n>`). Taken by character, not by byte: `&code[0..1]`
/// panicked on an empty or multibyte code (latent-audit L20).
fn category1_initial(category1_code: &str) -> Result<char, CategoryError> {
    category1_code
        .chars()
        .next()
        .ok_or(CategoryError::NotFound)
}

impl CategoryService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Populate default categories for a new user
    /// This will be called when a general user is registered
    pub async fn populate_default_categories(&self, user_id: i64) -> Result<(), CategoryError> {
        let mut tx = self.pool.begin().await?;
        populate_default_categories_in_tx(&mut tx, user_id).await?;
        tx.commit().await?;
        Ok(())
    }
}


/// Seed the default categories for `user_id` inside the caller's
/// transaction, so user registration can create the user and its
/// categories atomically (latent-audit L26). A no-op when the user already
/// has CATEGORY2 rows.
pub(crate) async fn populate_default_categories_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
) -> Result<(), CategoryError> {
    // Check if categories already exist for this user (check CATEGORY2, not CATEGORY1)
    let count: i64 = sqlx::query_scalar(sql_queries::CATEGORY2_COUNT_BY_USER)
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await?;
    
    if count > 0 {
        // Categories already populated
        return Ok(());
    }
    
    // Replace :pUserID placeholder with actual user_id
    let sql_content = sql_queries::DEFAULT_CATEGORIES_SEED.replace(":pUserID", &user_id.to_string());
    
    // First, create CATEGORY1 (fixed categories)
    let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    
    // Insert CATEGORY1 records
    let category1_data = [
        ("EXPENSE", 1, "支出"),
        ("INCOME", 2, "収入"),
        ("TRANSFER", 3, "振替"),
    ];
    
    for (code, order, name) in category1_data.iter() {
        sqlx::query(sql_queries::CATEGORY_INSERT_CATEGORY1)
            .bind(user_id)
            .bind(code)
            .bind(order)
            .bind(name)
            .bind(&now)
            .execute(&mut **tx)
            .await?;
    }
    
    // Insert CATEGORY1_I18N records
    let category1_i18n = [
        ("EXPENSE", "en", "Expense"),
        ("EXPENSE", "ja", "支出"),
        ("INCOME", "en", "Income"),
        ("INCOME", "ja", "収入"),
        ("TRANSFER", "en", "Transfer"),
        ("TRANSFER", "ja", "振替"),
    ];
    
    for (code, lang, name) in category1_i18n.iter() {
        sqlx::query(sql_queries::CATEGORY_INSERT_CATEGORY1_I18N)
            .bind(user_id)
            .bind(code)
            .bind(lang)
            .bind(name)
            .bind(&now)
            .execute(&mut **tx)
            .await?;
    }
    
    // Execute SQL statements
    // Split by semicolon and filter out comments and empty lines
    for statement in sql_content.split(';') {
        let statement = statement.trim();
        
        // Skip empty statements
        if statement.is_empty() {
            continue;
        }
        
        // Skip comment-only statements
        let lines: Vec<&str> = statement.lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.starts_with("--"))
            .collect();
        
        if lines.is_empty() {
            continue;
        }
        
        // Reconstruct statement without comment-only lines
        let clean_statement = lines.join(" ");
        
        sqlx::query(&clean_statement)
            .execute(&mut **tx)
            .await?;
    }
    
    Ok(())
}

mod tree;
mod edit;
mod order;

#[cfg(test)]
#[path = "unit_tests/category.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/category.rs"]
mod latent_audit;

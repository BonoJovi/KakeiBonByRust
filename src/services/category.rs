use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use crate::api_error::ApiError;
use crate::{sql_queries, consts};

const ENTITY_LABEL: &str = "Category";

#[derive(Debug)]
pub enum CategoryError {
    DatabaseError(sqlx::Error),
    DuplicateName(String),
    Validation(String),
    NotFound,
}

impl std::fmt::Display for CategoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CategoryError::DatabaseError(e) => write!(f, "Database error: {}", e),
            CategoryError::DuplicateName(name) => write!(f, "Category name '{}' already exists", name),
            CategoryError::Validation(msg) => write!(f, "{}", msg),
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
///   - `Validation(msg)`     → `validation` (message preserved for logs)
///   - `DatabaseError(e)`    → `database`
impl From<CategoryError> for ApiError {
    fn from(err: CategoryError) -> Self {
        match err {
            CategoryError::NotFound => ApiError::not_found(ENTITY_LABEL),
            CategoryError::DuplicateName(_) => ApiError::duplicate_name(ENTITY_LABEL),
            CategoryError::Validation(msg) => ApiError::validation(msg),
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

    // -----------------------------------------------------------------
    // PR9 (Fable-5 #28): shared bilingual-duplicate checkers
    //
    // Both add and update paths for CATEGORY2 / CATEGORY3 need the same
    // 4-way check against CATEGORY{2,3}_I18N: the incoming JA / EN
    // names must not already exist in either lang column, in either
    // direction (`ja in ja`, `en in en`, `ja in en`, `en in ja`). The
    // original code duplicated that block 16 times (4 checks × 4
    // callers) with subtly different bind orders between the ADD and
    // EXCLUDING SQL constants — a bug waiting to happen the next time
    // one of the four SQL clauses was extended.
    //
    // The helpers below take `exclude_code: Option<&str>` and dispatch
    // to the matching SQL: `None` → ADD variant (add flow), `Some(code)`
    // → EXCLUDING variant (update flow, exclude the row being edited).
    // Bind order per SQL is encoded once inside the helper so the
    // callers can never get it wrong.

    /// Return `Err(DuplicateName(name))` if either of the two incoming
    /// CATEGORY2 names collides with any existing CATEGORY2_I18N row
    /// in the (user, cat1) scope, across either lang. Pass
    /// `exclude_code = Some(cat2)` from the update path.
    async fn check_category2_bilingual_duplicate(
        &self,
        user_id: i64,
        category1_code: &str,
        exclude_code: Option<&str>,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        for (name, lang) in [
            (name_ja, "ja"),
            (name_en, "en"),
            (name_ja, "en"),
            (name_en, "ja"),
        ] {
            let count: i64 = match exclude_code {
                None => sqlx::query_scalar(sql_queries::CATEGORY2_CHECK_DUPLICATE_NAME)
                    .bind(user_id)
                    .bind(category1_code)
                    .bind(name)
                    .bind(lang)
                    .fetch_one(&self.pool)
                    .await?,
                Some(code) => {
                    // CATEGORY2_CHECK_DUPLICATE_NAME_EXCLUDING binds
                    // `(user_id, cat1, exclude_code, lang, name)` — the
                    // LANG / NAME columns are ordered differently to
                    // the ADD constant, so keep the bind order fenced
                    // in here rather than at each call site.
                    sqlx::query_scalar(sql_queries::CATEGORY2_CHECK_DUPLICATE_NAME_EXCLUDING)
                        .bind(user_id)
                        .bind(category1_code)
                        .bind(code)
                        .bind(lang)
                        .bind(name)
                        .fetch_one(&self.pool)
                        .await?
                }
            };
            if count > 0 {
                return Err(CategoryError::DuplicateName(name.to_string()));
            }
        }
        Ok(())
    }

    /// Same shape as [`check_category2_bilingual_duplicate`] for the
    /// CATEGORY3 level. The extra `category2_code` bind lives in both
    /// SQL constants so it's threaded through explicitly.
    async fn check_category3_bilingual_duplicate(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        exclude_code: Option<&str>,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        for (name, lang) in [
            (name_ja, "ja"),
            (name_en, "en"),
            (name_ja, "en"),
            (name_en, "ja"),
        ] {
            let count: i64 = match exclude_code {
                None => sqlx::query_scalar(sql_queries::CATEGORY3_CHECK_DUPLICATE_NAME)
                    .bind(user_id)
                    .bind(category1_code)
                    .bind(category2_code)
                    .bind(name)
                    .bind(lang)
                    .fetch_one(&self.pool)
                    .await?,
                Some(code) => sqlx::query_scalar(sql_queries::CATEGORY3_CHECK_DUPLICATE_NAME_EXCLUDING)
                    .bind(user_id)
                    .bind(category1_code)
                    .bind(category2_code)
                    .bind(code)
                    .bind(lang)
                    .bind(name)
                    .fetch_one(&self.pool)
                    .await?,
            };
            if count > 0 {
                return Err(CategoryError::DuplicateName(name.to_string()));
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------
    // PR9 (Fable-5 #27): shared display-order swap helpers
    //
    // The 4 `move_category{2,3}_{up,down}` publics were structural
    // clones: fetch current order, add ±1, look up the sibling at
    // that target, and if one exists, run two UPDATEs inside a tx.
    // The `<= 1` guard on the `_up` variants was redundant — when
    // current_order is 1 the target is 0 and the sibling lookup
    // returns None, which the `if let Some(...)` arm already
    // treats as a no-op. Two internal helpers below (one per level)
    // consume `delta = ±1`, and the 4 publics each collapse to a
    // one-line wrapper. Since scan2-M5 the sign of `delta` only picks
    // the direction: the sibling is the nearest visible one, whose
    // order number need not be adjacent.

    async fn swap_category2_with_sibling(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        delta: i64,
    ) -> Result<(), CategoryError> {
        // A missing row is `not_found`, not a raw RowNotFound database error
        // (latent-audit L19).
        let current_order: i64 = sqlx::query_scalar(sql_queries::CATEGORY2_GET_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(CategoryError::NotFound)?;

        // Swap with the nearest *visible* sibling: hidden ones are listed
        // after the visible ones, so swapping with one moves nothing on
        // screen (scan2-M5). A missing sibling means there is nothing to
        // swap with (no-op). Any other database error must reach the
        // caller instead of being reported as success.
        let sibling_query = if delta < 0 {
            sql_queries::CATEGORY2_GET_PREV_VISIBLE_SIBLING
        } else {
            sql_queries::CATEGORY2_GET_NEXT_VISIBLE_SIBLING
        };
        let sibling: Option<(String, i64)> = sqlx::query_as(sibling_query)
            .bind(user_id)
            .bind(category1_code)
            .bind(current_order)
            .fetch_optional(&self.pool)
            .await?;

        if let Some((sibling_code, target_order)) = sibling {
            let mut tx = self.pool.begin().await?;
            // Move current to target.
            sqlx::query(sql_queries::CATEGORY2_UPDATE_ORDER)
                .bind(target_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .execute(&mut *tx)
                .await?;
            // Move sibling to the old current position.
            sqlx::query(sql_queries::CATEGORY2_UPDATE_ORDER)
                .bind(current_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(&sibling_code)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
        }

        Ok(())
    }

    async fn swap_category3_with_sibling(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
        delta: i64,
    ) -> Result<(), CategoryError> {
        // A missing row is `not_found`, not a raw RowNotFound database error
        // (latent-audit L19).
        let current_order: i64 = sqlx::query_scalar(sql_queries::CATEGORY3_GET_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(category3_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(CategoryError::NotFound)?;

        // Nearest visible sibling, as for CATEGORY2 (scan2-M5).
        let sibling_query = if delta < 0 {
            sql_queries::CATEGORY3_GET_PREV_VISIBLE_SIBLING
        } else {
            sql_queries::CATEGORY3_GET_NEXT_VISIBLE_SIBLING
        };
        let sibling: Option<(String, i64)> = sqlx::query_as(sibling_query)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(current_order)
            .fetch_optional(&self.pool)
            .await?;

        if let Some((sibling_code, target_order)) = sibling {
            let mut tx = self.pool.begin().await?;
            sqlx::query(sql_queries::CATEGORY3_UPDATE_ORDER)
                .bind(target_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(category3_code)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::CATEGORY3_UPDATE_ORDER)
                .bind(current_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(&sibling_code)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
        }

        Ok(())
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
    
    // Seed SQL is embedded at compile time. Reading from a CWD-relative
    // path silently works under `cargo tauri dev` (CWD = project root) but
    // crashes installed .msi/.exe builds because the install directory is
    // the CWD and `res/sql/default_categories_seed.sql` isn't shipped there.
    const DEFAULT_CATEGORIES_SEED: &str = include_str!("../../res/sql/default_categories_seed.sql");

    // Replace :pUserID placeholder with actual user_id
    let sql_content = DEFAULT_CATEGORIES_SEED.replace(":pUserID", &user_id.to_string());
    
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
    let cat1_i18n = [
        ("EXPENSE", "en", "Expense"),
        ("EXPENSE", "ja", "支出"),
        ("INCOME", "en", "Income"),
        ("INCOME", "ja", "収入"),
        ("TRANSFER", "en", "Transfer"),
        ("TRANSFER", "ja", "振替"),
    ];
    
    for (code, lang, name) in cat1_i18n.iter() {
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
        let stmt = statement.trim();
        
        // Skip empty statements
        if stmt.is_empty() {
            continue;
        }
        
        // Skip comment-only statements
        let lines: Vec<&str> = stmt.lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.starts_with("--"))
            .collect();
        
        if lines.is_empty() {
            continue;
        }
        
        // Reconstruct statement without comment-only lines
        let clean_stmt = lines.join(" ");
        
        sqlx::query(&clean_stmt)
            .execute(&mut **tx)
            .await?;
    }
    
    Ok(())
}

impl CategoryService {
    
    /// Get all category1 for a user
    pub async fn get_category1_list(&self, user_id: i64, lang_code: &str) -> Result<Vec<Category1>, CategoryError> {
        let rows = sqlx::query_as::<_, Category1>(sql_queries::CATEGORY1_LIST)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        
        Ok(rows)
    }
    
    /// Get category tree with internationalization.
    ///
    /// PR11 (Fable-5 #31): rewritten from a 1 + N + N×M nested-query
    /// loop into 3 flat queries followed by Rust-side HashMap
    /// grouping. A new user with the default 3 CATEGORY1 × ~10
    /// CATEGORY2 × ~5 CATEGORY3 layout would previously issue
    /// 1 + 3 + 30 = 34 queries every time the transaction form loaded
    /// its category dropdowns; now it issues 3.
    pub async fn get_category_tree(&self, user_id: i64, lang_code: &str) -> Result<serde_json::Value, CategoryError> {
        use serde_json::json;
        use std::collections::HashMap;

        // 3 flat queries. Both cat2 and cat3 rows are pre-ordered by
        // (parent code, DISPLAY_ORDER) so downstream grouping preserves
        // the display order per parent without re-sorting.
        let cat1_rows = sqlx::query(sql_queries::CATEGORY1_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let cat2_rows = sqlx::query(sql_queries::CATEGORY2_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let cat3_rows = sqlx::query(sql_queries::CATEGORY3_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        // Bucket cat3 by (cat1_code, cat2_code) — this is the join key
        // the outer loop consumes. We build the JSON leaves eagerly so
        // the inner loop below is a plain HashMap lookup.
        let mut cat3_by_parent: HashMap<(String, String), Vec<serde_json::Value>> = HashMap::new();
        for row in &cat3_rows {
            let cat1_code: String = row.get("CATEGORY1_CODE");
            let cat2_code: String = row.get("CATEGORY2_CODE");
            let leaf = json!({
                "category3_code": row.get::<String, _>("CATEGORY3_CODE"),
                "category3_name_i18n": row.get::<String, _>("name"),
                "display_order": row.get::<i64, _>("DISPLAY_ORDER")
            });
            cat3_by_parent.entry((cat1_code, cat2_code)).or_default().push(leaf);
        }

        // Bucket cat2 by cat1_code, emitting the fully assembled
        // {category2, children} nodes.
        let mut cat2_by_parent: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
        for row in &cat2_rows {
            let cat1_code: String = row.get("CATEGORY1_CODE");
            let cat2_code: String = row.get("CATEGORY2_CODE");
            let cat2_name: String = row.get("name");
            let cat2_order: i64 = row.get("DISPLAY_ORDER");
            let children = cat3_by_parent
                .remove(&(cat1_code.clone(), cat2_code.clone()))
                .unwrap_or_default();
            cat2_by_parent.entry(cat1_code).or_default().push(json!({
                "category2": {
                    "category2_code": cat2_code,
                    "category2_name_i18n": cat2_name,
                    "display_order": cat2_order
                },
                "children": children
            }));
        }

        // Walk cat1 in its display order (already sorted by the SQL) and
        // attach the matching cat2 bucket.
        let categories: Vec<_> = cat1_rows
            .iter()
            .map(|row| {
                let cat1_code: String = row.get("CATEGORY1_CODE");
                let cat1_name: String = row.get("name");
                let cat1_order: i64 = row.get("DISPLAY_ORDER");
                let children = cat2_by_parent.remove(&cat1_code).unwrap_or_default();
                json!({
                    "category1": {
                        "category1_code": cat1_code,
                        "category1_name_i18n": cat1_name,
                        "display_order": cat1_order
                    },
                    "children": children
                })
            })
            .collect();

        Ok(json!(categories))
    }

    /// Get category tree including disabled items (for management screen).
    /// Same 3-flat-queries shape as [`get_category_tree`] plus the
    /// `is_disabled` fields the management UI needs.
    pub async fn get_category_tree_all(&self, user_id: i64, lang_code: &str) -> Result<serde_json::Value, CategoryError> {
        use serde_json::json;
        use std::collections::HashMap;

        let cat1_rows = sqlx::query(sql_queries::CATEGORY1_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let cat2_rows = sqlx::query(sql_queries::CATEGORY2_TREE_ALL)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let cat3_rows = sqlx::query(sql_queries::CATEGORY3_TREE_ALL)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let mut cat3_by_parent: HashMap<(String, String), Vec<serde_json::Value>> = HashMap::new();
        for row in &cat3_rows {
            let cat1_code: String = row.get("CATEGORY1_CODE");
            let cat2_code: String = row.get("CATEGORY2_CODE");
            let leaf = json!({
                "category3_code": row.get::<String, _>("CATEGORY3_CODE"),
                "category3_name_i18n": row.get::<String, _>("name"),
                "display_order": row.get::<i64, _>("DISPLAY_ORDER"),
                "is_disabled": row.get::<i64, _>("IS_DISABLED")
            });
            cat3_by_parent.entry((cat1_code, cat2_code)).or_default().push(leaf);
        }

        let mut cat2_by_parent: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
        for row in &cat2_rows {
            let cat1_code: String = row.get("CATEGORY1_CODE");
            let cat2_code: String = row.get("CATEGORY2_CODE");
            let cat2_name: String = row.get("name");
            let cat2_order: i64 = row.get("DISPLAY_ORDER");
            let cat2_disabled: i64 = row.get("IS_DISABLED");
            let children = cat3_by_parent
                .remove(&(cat1_code.clone(), cat2_code.clone()))
                .unwrap_or_default();
            cat2_by_parent.entry(cat1_code).or_default().push(json!({
                "category2": {
                    "category2_code": cat2_code,
                    "category2_name_i18n": cat2_name,
                    "display_order": cat2_order,
                    "is_disabled": cat2_disabled
                },
                "children": children
            }));
        }

        let categories: Vec<_> = cat1_rows
            .iter()
            .map(|row| {
                let cat1_code: String = row.get("CATEGORY1_CODE");
                let cat1_name: String = row.get("name");
                let cat1_order: i64 = row.get("DISPLAY_ORDER");
                let children = cat2_by_parent.remove(&cat1_code).unwrap_or_default();
                json!({
                    "category1": {
                        "category1_code": cat1_code,
                        "category1_name_i18n": cat1_name,
                        "display_order": cat1_order
                    },
                    "children": children
                })
            })
            .collect();

        Ok(json!(categories))
    }

    /// Re-enable a disabled CATEGORY2 and its child CATEGORY3 entries —
    /// the mirror of `disable_category2`, which hides both. Without the
    /// child step the CATEGORY2 came back with an empty CATEGORY3 dropdown
    /// (latent-audit M8).
    /// Every child comes back, including a CATEGORY3 that was hidden on its
    /// own before the CATEGORY2 was hidden: accepted as the specification
    /// and documented in the user manual (scan2-M6).
    pub async fn enable_category2(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        let mut tx = self.pool.begin().await?;

        // Re-enable the CATEGORY2 itself. The UPDATE only matches a disabled
        // row, so zero rows means it is already enabled or does not exist.
        let result = sqlx::query(sql_queries::CATEGORY2_ENABLE)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            // Already enabled: nothing to do, and the children must stay as
            // they are — a CATEGORY3 hidden on its own would otherwise be
            // shown again by a repeated / stale enable (CodeRabbit on #146).
            let exists = sqlx::query(sql_queries::CATEGORY2_GET_ORDER)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .fetch_optional(&mut *tx)
                .await?
                .is_some();
            return if exists { Ok(()) } else { Err(CategoryError::NotFound) };
        }

        // Hidden → shown: re-enable its child CATEGORY3 entries
        // (may be zero — that is fine)
        sqlx::query(sql_queries::CATEGORY3_ENABLE_BY_CATEGORY2)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Re-enable a disabled CATEGORY3
    pub async fn enable_category3(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        let result = sqlx::query(sql_queries::CATEGORY3_ENABLE)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(category3_code)
            .execute(&self.pool)
            .await?;
        // Must hit exactly one row; zero means the CATEGORY3 does not exist
        // (latent-audit L19).
        if result.rows_affected() == 0 {
            return Err(CategoryError::NotFound);
        }
        Ok(())
    }

    /// Add a new category2 (middle category)
    pub async fn add_category2(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_name_ja: &str,
        category2_name_en: &str,
    ) -> Result<String, CategoryError> {
        validate_i18n_name_length(category2_name_ja, "Japanese name")?;
        validate_i18n_name_length(category2_name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — 16 blocks collapsed to 1 call.
        self.check_category2_bilingual_duplicate(
            user_id,
            category1_code,
            None,
            category2_name_ja,
            category2_name_en,
        )
        .await?;

        // Everything below runs in one transaction, so a failure (e.g. on
        // an i18n insert) leaves no half-created CATEGORY2 behind
        // (latent-audit L18).
        let mut tx = self.pool.begin().await?;

        // The parent must exist. This also rejects an empty or unknown
        // code before it is used to build the new code (latent-audit L20).
        let category1_exists = sqlx::query(sql_queries::CATEGORY1_EXISTS)
            .bind(user_id)
            .bind(category1_code)
            .fetch_optional(&mut *tx)
            .await?
            .is_some();
        if !category1_exists {
            return Err(CategoryError::NotFound);
        }
        let initial = category1_initial(category1_code)?;

        // Generate new category2_code: count + 1, skipping any code already
        // taken under this CATEGORY1 (e.g. after rows were added out of
        // sequence).
        let count: i64 = sqlx::query_scalar(sql_queries::CATEGORY2_COUNT_BY_USER_AND_CATEGORY1)
            .bind(user_id)
            .bind(category1_code)
            .fetch_one(&mut *tx)
            .await?;
        let mut n = count + 1;
        let category2_code = loop {
            let candidate = format!("C2_{}_{}", initial, n);
            let taken: Option<i64> = sqlx::query_scalar(sql_queries::CATEGORY2_GET_ORDER)
                .bind(user_id)
                .bind(category1_code)
                .bind(&candidate)
                .fetch_optional(&mut *tx)
                .await?;
            if taken.is_none() {
                break candidate;
            }
            n += 1;
        };
        
        // Get max display_order
        let max_order_row = sqlx::query(sql_queries::CATEGORY2_GET_MAX_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .fetch_one(&mut *tx)
            .await?;
        let max_order: i64 = max_order_row.get("max_order");
        let new_order = max_order + 1;
        
        // Insert category2
        sqlx::query(sql_queries::CATEGORY2_INSERT)
            .bind(user_id)
            .bind(category1_code)
            .bind(&category2_code)
            .bind(new_order)
            .bind(category2_name_en) // Default name (English)
            .execute(&mut *tx)
            .await?;
        
        // Insert i18n records
        for (lang, name) in [("ja", category2_name_ja), ("en", category2_name_en)] {
            sqlx::query(sql_queries::CATEGORY2_I18N_INSERT)
                .bind(user_id)
                .bind(category1_code)
                .bind(&category2_code)
                .bind(lang)
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        
        Ok(category2_code)
    }
    
    /// Add a new category3 (minor category)
    pub async fn add_category3(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_name_ja: &str,
        category3_name_en: &str,
    ) -> Result<String, CategoryError> {
        validate_i18n_name_length(category3_name_ja, "Japanese name")?;
        validate_i18n_name_length(category3_name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — see the CATEGORY2 add
        // caller above; identical 4-check contract via the shared helper.
        self.check_category3_bilingual_duplicate(
            user_id,
            category1_code,
            category2_code,
            None,
            category3_name_ja,
            category3_name_en,
        )
        .await?;

        // One transaction for the whole insert (latent-audit L18).
        let mut tx = self.pool.begin().await?;

        // The parent CATEGORY2 (and so its CATEGORY1) must exist; this also
        // rejects an empty or unknown code before any code is built from it
        // (latent-audit L20).
        let parent_exists: Option<i64> = sqlx::query_scalar(sql_queries::CATEGORY2_GET_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_optional(&mut *tx)
            .await?;
        if parent_exists.is_none() {
            return Err(CategoryError::NotFound);
        }

        // Generate new category3_code from the parent's full code: C2_E_11
        // → C3_E_11_<n>, matching the seed data (C3_E_1_1 under C2_E_1).
        // The old code used only the parent code's last character, so
        // C2_E_1 and C2_E_11 both produced C3_E_1_<n>. The transaction
        // search filters on the CATEGORY3 code alone, so such a collision
        // matched the wrong transactions (latent-audit L20). The number
        // starts at count + 1 and skips any code used anywhere in the
        // user's tree.
        let parent_part = category2_code.strip_prefix("C2_").unwrap_or(category2_code);
        let count: i64 = sqlx::query_scalar(sql_queries::CATEGORY3_COUNT_BY_USER_AND_CATEGORY2)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_one(&mut *tx)
            .await?;
        let mut n = count + 1;
        let category3_code = loop {
            let candidate = format!("C3_{}_{}", parent_part, n);
            let taken = sqlx::query(sql_queries::CATEGORY3_CODE_EXISTS_FOR_USER)
                .bind(user_id)
                .bind(&candidate)
                .fetch_optional(&mut *tx)
                .await?
                .is_some();
            if !taken {
                break candidate;
            }
            n += 1;
        };
        
        // Get max display_order
        let max_order_row = sqlx::query(sql_queries::CATEGORY3_GET_MAX_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_one(&mut *tx)
            .await?;
        let max_order: i64 = max_order_row.get("max_order");
        let new_order = max_order + 1;
        
        // Insert category3
        sqlx::query(sql_queries::CATEGORY3_INSERT)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(&category3_code)
            .bind(new_order)
            .bind(category3_name_en) // Default name (English)
            .execute(&mut *tx)
            .await?;
        
        // Insert i18n records
        for (lang, name) in [("ja", category3_name_ja), ("en", category3_name_en)] {
            sqlx::query(sql_queries::CATEGORY3_I18N_INSERT)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(&category3_code)
                .bind(lang)
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        
        Ok(category3_code)
    }
    
    /// Get category2 data for editing
    ///
    /// Uses `fetch_optional` so a concurrently disabled/deleted row surfaces
    /// as `CategoryError::NotFound` (mapped by the frontend to a dedicated
    /// `not_found` toast) instead of leaking a raw sqlx `RowNotFound` string
    /// through the generic save-error path — matching the Shop/Product/
    /// Manufacturer master-audit pattern (PR #75/#76/#77).
    pub async fn get_category2_for_edit(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<CategoryForEdit, CategoryError> {
        let row = sqlx::query(sql_queries::CATEGORY2_GET_FOR_EDIT)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(CategoryError::NotFound)?;

        Ok(CategoryForEdit {
            code: row.get("CATEGORY2_CODE"),
            name_ja: row.get("name_ja"),
            name_en: row.get("name_en"),
        })
    }

    /// Get category3 data for editing (see `get_category2_for_edit` for the
    /// not-found handling rationale).
    pub async fn get_category3_for_edit(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<CategoryForEdit, CategoryError> {
        let row = sqlx::query(sql_queries::CATEGORY3_GET_FOR_EDIT)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(category3_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(CategoryError::NotFound)?;

        Ok(CategoryForEdit {
            code: row.get("CATEGORY3_CODE"),
            name_ja: row.get("name_ja"),
            name_en: row.get("name_en"),
        })
    }
    
    /// Update category2 i18n names
    pub async fn update_category2_i18n(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        validate_i18n_name_length(name_ja, "Japanese name")?;
        validate_i18n_name_length(name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — 16 blocks collapsed
        // to 1 call. `Some(category2_code)` excludes the row being
        // edited.
        self.check_category2_bilingual_duplicate(
            user_id,
            category1_code,
            Some(category2_code),
            name_ja,
            name_en,
        )
        .await?;

        // Both names in one transaction, and each must hit its row: a missing
        // CATEGORY2 is `not_found` instead of a silent success, and a
        // failure leaves neither name changed (latent-audit L18).
        let mut tx = self.pool.begin().await?;
        for (name, lang) in [(name_ja, "ja"), (name_en, "en")] {
            let result = sqlx::query(sql_queries::CATEGORY2_I18N_UPDATE)
                .bind(name)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(lang)
                .execute(&mut *tx)
                .await?;
            if result.rows_affected() == 0 {
                return Err(CategoryError::NotFound);
            }
        }
        tx.commit().await?;

        Ok(())
    }
    
    /// Update category3 i18n names
    pub async fn update_category3_i18n(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        validate_i18n_name_length(name_ja, "Japanese name")?;
        validate_i18n_name_length(name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — see update_category2_i18n
        // above; identical contract.
        self.check_category3_bilingual_duplicate(
            user_id,
            category1_code,
            category2_code,
            Some(category3_code),
            name_ja,
            name_en,
        )
        .await?;

        // Both names in one transaction, and each must hit its row: a missing
        // CATEGORY3 is `not_found` instead of a silent success, and a
        // failure leaves neither name changed (latent-audit L18).
        let mut tx = self.pool.begin().await?;
        for (name, lang) in [(name_ja, "ja"), (name_en, "en")] {
            let result = sqlx::query(sql_queries::CATEGORY3_I18N_UPDATE)
                .bind(name)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(category3_code)
                .bind(lang)
                .execute(&mut *tx)
                .await?;
            if result.rows_affected() == 0 {
                return Err(CategoryError::NotFound);
            }
        }
        tx.commit().await?;

        Ok(())
    }
    
    /// Move a CATEGORY2 up in the display order. PR9 (Fable-5 #27):
    /// one-line wrapper over the shared swap helper. The old
    /// `current_order <= 1` early-return was redundant because the
    /// sibling lookup finds nothing before the first row and the
    /// helper's `if let Some(...)` arm already treats that as a no-op.
    pub async fn move_category2_up(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category2_with_sibling(user_id, category1_code, category2_code, -1)
            .await
    }

    /// Move a CATEGORY2 down in the display order.
    pub async fn move_category2_down(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category2_with_sibling(user_id, category1_code, category2_code, 1)
            .await
    }

    /// Move a CATEGORY3 up in the display order.
    pub async fn move_category3_up(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category3_with_sibling(
            user_id,
            category1_code,
            category2_code,
            category3_code,
            -1,
        )
        .await
    }

    /// Move a CATEGORY3 down in the display order.
    pub async fn move_category3_down(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category3_with_sibling(
            user_id,
            category1_code,
            category2_code,
            category3_code,
            1,
        )
        .await
    }

    /// Disable (hide) a CATEGORY2 and its child CATEGORY3 entries
    ///
    /// The CATEGORY3 disable can legitimately touch zero rows (a leaf
    /// category), so its `rows_affected` is not checked. The CATEGORY2
    /// disable itself must hit exactly one row — zero means the target was
    /// removed by another window and we return `NotFound` (matches
    /// Shop/Product/Manufacturer master-audit contract, PR #75/#76/#77).
    pub async fn disable_category2(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        let mut tx = self.pool.begin().await?;

        // Disable all child CATEGORY3 entries (may be zero — that is fine)
        sqlx::query(sql_queries::CATEGORY3_DISABLE_BY_CATEGORY2)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        // Disable the CATEGORY2 itself — must hit exactly one row
        let result = sqlx::query(sql_queries::CATEGORY2_DELETE_LOGICAL)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(CategoryError::NotFound);
        }

        tx.commit().await?;
        Ok(())
    }

    /// Disable (hide) a CATEGORY3
    ///
    /// Returns `NotFound` when the target row is already gone (concurrent
    /// removal from another window), so the frontend can show the dedicated
    /// `not_found` toast and reload the tree.
    pub async fn disable_category3(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        let result = sqlx::query(sql_queries::CATEGORY3_DELETE_LOGICAL)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(category3_code)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(CategoryError::NotFound);
        }

        Ok(())
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct Category1 {
    #[sqlx(rename = "USER_ID")]
    pub user_id: i64,
    #[sqlx(rename = "CATEGORY1_CODE")]
    pub category1_code: String,
    #[sqlx(rename = "DISPLAY_ORDER")]
    pub display_order: i64,
    #[sqlx(rename = "CATEGORY1_NAME")]
    pub category1_name: String,
    #[sqlx(rename = "IS_DISABLED")]
    pub is_disabled: i64,
}

#[derive(Debug, serde::Serialize)]
pub struct CategoryForEdit {
    pub code: String,
    pub name_ja: String,
    pub name_en: String,
}

#[cfg(test)]
#[path = "unit_tests/category.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/category.rs"]
mod latent_audit;

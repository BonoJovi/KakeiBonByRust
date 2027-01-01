use super::*;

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

        // 3 flat queries. Both category2 and category3 rows are pre-ordered by
        // (parent code, DISPLAY_ORDER) so downstream grouping preserves
        // the display order per parent without re-sorting.
        let category1_rows = sqlx::query(sql_queries::CATEGORY1_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let category2_rows = sqlx::query(sql_queries::CATEGORY2_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let category3_rows = sqlx::query(sql_queries::CATEGORY3_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        // Bucket category3 by (category1_code, category2_code) — this is the join key
        // the outer loop consumes. We build the JSON leaves eagerly so
        // the inner loop below is a plain HashMap lookup.
        let mut category3_by_parent: HashMap<(String, String), Vec<serde_json::Value>> = HashMap::new();
        for row in &category3_rows {
            let category1_code: String = row.get("CATEGORY1_CODE");
            let category2_code: String = row.get("CATEGORY2_CODE");
            let leaf = json!({
                "category3_code": row.get::<String, _>("CATEGORY3_CODE"),
                "category3_name_i18n": row.get::<String, _>("name"),
                "display_order": row.get::<i64, _>("DISPLAY_ORDER")
            });
            category3_by_parent.entry((category1_code, category2_code)).or_default().push(leaf);
        }

        // Bucket category2 by category1_code, emitting the fully assembled
        // {category2, children} nodes.
        let mut category2_by_parent: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
        for row in &category2_rows {
            let category1_code: String = row.get("CATEGORY1_CODE");
            let category2_code: String = row.get("CATEGORY2_CODE");
            let category2_name: String = row.get("name");
            let category2_order: i64 = row.get("DISPLAY_ORDER");
            let children = category3_by_parent
                .remove(&(category1_code.clone(), category2_code.clone()))
                .unwrap_or_default();
            category2_by_parent.entry(category1_code).or_default().push(json!({
                "category2": {
                    "category2_code": category2_code,
                    "category2_name_i18n": category2_name,
                    "display_order": category2_order
                },
                "children": children
            }));
        }

        // Walk category1 in its display order (already sorted by the SQL) and
        // attach the matching category2 bucket.
        let categories: Vec<_> = category1_rows
            .iter()
            .map(|row| {
                let category1_code: String = row.get("CATEGORY1_CODE");
                let category1_name: String = row.get("name");
                let category1_order: i64 = row.get("DISPLAY_ORDER");
                let children = category2_by_parent.remove(&category1_code).unwrap_or_default();
                json!({
                    "category1": {
                        "category1_code": category1_code,
                        "category1_name_i18n": category1_name,
                        "display_order": category1_order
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

        let category1_rows = sqlx::query(sql_queries::CATEGORY1_TREE)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let category2_rows = sqlx::query(sql_queries::CATEGORY2_TREE_ALL)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        let category3_rows = sqlx::query(sql_queries::CATEGORY3_TREE_ALL)
            .bind(lang_code)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let mut category3_by_parent: HashMap<(String, String), Vec<serde_json::Value>> = HashMap::new();
        for row in &category3_rows {
            let category1_code: String = row.get("CATEGORY1_CODE");
            let category2_code: String = row.get("CATEGORY2_CODE");
            let leaf = json!({
                "category3_code": row.get::<String, _>("CATEGORY3_CODE"),
                "category3_name_i18n": row.get::<String, _>("name"),
                "display_order": row.get::<i64, _>("DISPLAY_ORDER"),
                "is_disabled": row.get::<i64, _>("IS_DISABLED")
            });
            category3_by_parent.entry((category1_code, category2_code)).or_default().push(leaf);
        }

        let mut category2_by_parent: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
        for row in &category2_rows {
            let category1_code: String = row.get("CATEGORY1_CODE");
            let category2_code: String = row.get("CATEGORY2_CODE");
            let category2_name: String = row.get("name");
            let category2_order: i64 = row.get("DISPLAY_ORDER");
            let category2_disabled: i64 = row.get("IS_DISABLED");
            let children = category3_by_parent
                .remove(&(category1_code.clone(), category2_code.clone()))
                .unwrap_or_default();
            category2_by_parent.entry(category1_code).or_default().push(json!({
                "category2": {
                    "category2_code": category2_code,
                    "category2_name_i18n": category2_name,
                    "display_order": category2_order,
                    "is_disabled": category2_disabled
                },
                "children": children
            }));
        }

        let categories: Vec<_> = category1_rows
            .iter()
            .map(|row| {
                let category1_code: String = row.get("CATEGORY1_CODE");
                let category1_name: String = row.get("name");
                let category1_order: i64 = row.get("DISPLAY_ORDER");
                let children = category2_by_parent.remove(&category1_code).unwrap_or_default();
                json!({
                    "category1": {
                        "category1_code": category1_code,
                        "category1_name_i18n": category1_name,
                        "display_order": category1_order
                    },
                    "children": children
                })
            })
            .collect();

        Ok(json!(categories))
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
}

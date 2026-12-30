use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, FromRow};
use crate::api_error::ApiError;
use crate::services::like_escape::escape_like_pattern;
use crate::services::master_data::{self, MasterCrudSpec};
use crate::sql_queries;
use crate::validation;

/// Full description of the Product master's SQL surface + labels.
/// Fable-5 review #26.
const SPEC: MasterCrudSpec = MasterCrudSpec {
    entity_label: "Product",
    name_label: "Product name",
    check_duplicate_for_add_sql: sql_queries::PRODUCT_CHECK_DUPLICATE_FOR_ADD,
    check_duplicate_for_update_sql: sql_queries::PRODUCT_CHECK_DUPLICATE_FOR_UPDATE,
    delete_sql: sql_queries::PRODUCT_DELETE,
};

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Product {
    pub product_id: i64,
    pub user_id: i64,
    pub product_name: String,
    pub manufacturer_id: Option<i64>,
    pub manufacturer_name: Option<String>,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AddProductRequest {
    pub product_name: String,
    pub manufacturer_id: Option<i64>,
    pub memo: Option<String>,
    pub is_disabled: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub product_name: String,
    pub manufacturer_id: Option<i64>,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
}

/// Get all products for a user
pub async fn get_products(pool: &SqlitePool, user_id: i64, include_disabled: bool) -> Result<Vec<Product>, ApiError> {
    let query = if include_disabled {
        sql_queries::PRODUCT_GET_ALL_INCLUDING_DISABLED
    } else {
        sql_queries::PRODUCT_GET_ALL
    };

    let products = sqlx::query_as::<_, Product>(query)
        .bind(user_id)
        .fetch_all(pool)
        .await?;

    Ok(products)
}

/// Product suggestions without a category. The Tauri command calls
/// `suggest_products` directly; this shorthand is kept for the module tests.
#[cfg(test)]
pub async fn search_products_by_name(
    pool: &SqlitePool,
    user_id: i64,
    query: &str,
) -> Result<Vec<Product>, ApiError> {
    suggest_products(pool, user_id, query, &SuggestCategory::default()).await
}

/// Category of the detail being entered, used to rank product suggestions.
#[derive(Debug, Default, Clone)]
pub struct SuggestCategory {
    pub category1_code: Option<String>,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
}

/// Product suggestions for the detail item-name field.
///
/// Products whose name contains `query` (all products for an empty query),
/// ranked: used in details of `category` first, then other used products,
/// both by most recent use; never-used products last, by name. At most 20.
pub async fn suggest_products(
    pool: &SqlitePool,
    user_id: i64,
    query: &str,
    category: &SuggestCategory,
) -> Result<Vec<Product>, ApiError> {
    // Fable-5 review #23 — the previous form was
    // `format!("%{}%", trimmed)`, which passed `%` and `_` through as
    // LIKE wildcards. A product named "果汁100%ジュース" typed as
    // "100%ジ" then matched "100リンゴジュース" too. Escape the query
    // and pair with `LIKE ? ESCAPE '\'` in
    // `sql_queries::PRODUCT_SEARCH_BY_NAME` so the metacharacters
    // match literally.
    let pattern = format!("%{}%", escape_like_pattern(query.trim()));
    let category3 = category.category3_code.as_deref().filter(|c| !c.is_empty());

    let products = sqlx::query_as::<_, Product>(sql_queries::PRODUCT_SEARCH_BY_NAME)
        .bind(category.category1_code.as_deref())
        .bind(category.category2_code.as_deref())
        .bind(category3)
        .bind(category3)
        .bind(user_id)
        .bind(user_id)
        .bind(&pattern)
        .fetch_all(pool)
        .await?;

    Ok(products)
}

/// Get a single product by ID. Kept for module tests only after the
/// Fable-5 #26 refactor. See shop.rs::get_shop_by_id for rationale.
#[allow(dead_code)]
pub async fn get_product_by_id(
    pool: &SqlitePool,
    user_id: i64,
    product_id: i64,
) -> Result<Option<Product>, ApiError> {
    master_data::fetch_by_id(pool, sql_queries::PRODUCT_GET_BY_ID, user_id, product_id).await
}

/// Add a new product
pub async fn add_product(
    pool: &SqlitePool,
    user_id: i64,
    request: AddProductRequest,
) -> Result<String, ApiError> {
    validation::validate_master_name(SPEC.name_label, &request.product_name)
        .map_err(ApiError::validation)?;
    validation::validate_memo("Memo", request.memo.as_ref())
        .map_err(ApiError::validation)?;

    // Verify manufacturer ownership. PRODUCTS.MANUFACTURER_ID's FK only
    // enforces "some manufacturer row exists" — it does not check that
    // the manufacturer belongs to `user_id`. Without this guard, a direct
    // `invoke` from user B with a `manufacturer_id` that belongs to user A
    // would silently attach one of B's products to A's manufacturer,
    // and the PRODUCT_GET_ALL LEFT JOIN would then show A's manufacturer
    // name on B's product row (JOIN scope is fixed in the same PR).
    // Fable-5 review #13.
    verify_manufacturer_ownership(pool, user_id, request.manufacturer_id).await?;

    master_data::check_duplicate_for_add(&SPEC, pool, user_id, &request.product_name).await?;

    let display_order = master_data::fetch_next_display_order(
        pool,
        sql_queries::PRODUCT_GET_NEXT_DISPLAY_ORDER,
        user_id,
    )
    .await?;

    let is_disabled = request.is_disabled.unwrap_or(0);
    master_data::validate_is_disabled(is_disabled)?;

    // A disabled / logically deleted product with the same name still holds
    // the UNIQUE slot, so reuse that row instead of inserting
    // (latent-audit M6).
    let revived = sqlx::query(sql_queries::PRODUCT_REVIVE_DISABLED_BY_NAME)
        .bind(is_disabled)
        .bind(&request.manufacturer_id)
        .bind(&request.memo)
        .bind(display_order)
        .bind(user_id)
        .bind(&request.product_name)
        .execute(pool)
        .await?
        .rows_affected();

    if revived == 0 {
        sqlx::query(sql_queries::PRODUCT_INSERT)
            .bind(user_id)
            .bind(&request.product_name)
            .bind(&request.manufacturer_id)
            .bind(&request.memo)
            .bind(display_order)
            .bind(is_disabled)
            .execute(pool)
            .await
            .map_err(|e| master_data::map_insert_error(&SPEC, e))?;
    }

    Ok("Product added successfully".to_string())
}

/// If `manufacturer_id` is `Some`, confirm the manufacturer exists AND
/// belongs to `user_id`. Returns `ApiError::manufacturer_not_found()`
/// otherwise, which the frontend classifier maps to a specific "選択した
/// メーカーが見つかりません" toast rather than the generic
/// "保存失敗" — because the failure blames the manufacturer field, not
/// the product row. `None` (no manufacturer) is always OK — products can
/// be registered without a manufacturer.
async fn verify_manufacturer_ownership(
    pool: &SqlitePool,
    user_id: i64,
    manufacturer_id: Option<i64>,
) -> Result<(), ApiError> {
    let Some(id) = manufacturer_id else {
        return Ok(());
    };
    let exists: Option<i64> = sqlx::query_scalar(sql_queries::MANUFACTURER_EXISTS_FOR_USER)
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(ApiError::manufacturer_not_found());
    }
    Ok(())
}

/// Update a product
pub async fn update_product(
    pool: &SqlitePool,
    user_id: i64,
    product_id: i64,
    request: UpdateProductRequest,
) -> Result<String, ApiError> {
    validation::validate_master_name(SPEC.name_label, &request.product_name)
        .map_err(ApiError::validation)?;
    validation::validate_memo("Memo", request.memo.as_ref())
        .map_err(ApiError::validation)?;
    master_data::validate_is_disabled(request.is_disabled)?;

    verify_manufacturer_ownership(pool, user_id, request.manufacturer_id).await?;

    master_data::check_duplicate_for_update(
        &SPEC,
        pool,
        user_id,
        product_id,
        &request.product_name,
    )
    .await?;

    // Pre-check + not_found is now derived from `rows_affected` on the
    // UPDATE itself (Fable-5 review #26). See shop.rs::update_shop for
    // rationale.
    let affected = sqlx::query(sql_queries::PRODUCT_UPDATE)
        .bind(&request.product_name)
        .bind(&request.manufacturer_id)
        .bind(&request.memo)
        .bind(request.display_order)
        .bind(request.is_disabled)
        .bind(user_id)
        .bind(product_id)
        .execute(pool)
        .await?
        .rows_affected();
    master_data::ensure_update_affected_one(&SPEC, affected)?;

    Ok("Product updated successfully".to_string())
}

/// Delete a product. Rejected with `ApiError::in_use("Product")` when any
/// transaction detail — from an active or disabled transaction — still
/// names this product (see `sql_queries::PRODUCT_CHECK_IN_USE`); otherwise
/// the row is removed. Hiding a product that is still in use is what
/// `IS_DISABLED` is for (latent-audit M7).
pub async fn delete_product(
    pool: &SqlitePool,
    user_id: i64,
    product_id: i64,
) -> Result<String, ApiError> {
    // Fable-5 review #14 — same TOCTOU-window closure as
    // `delete_shop` / `delete_manufacturer`. Check + delete now
    // run inside one transaction so the reference-count guard
    // and the delete can never be separated by a
    // concurrent transaction-detail insert.
    let mut tx = pool.begin().await?;
    let (in_use,): (i64,) = sqlx::query_as(sql_queries::PRODUCT_CHECK_IN_USE)
        .bind(user_id)
        .bind(product_id)
        .fetch_one(&mut *tx)
        .await?;
    master_data::reject_if_in_use(SPEC.entity_label, in_use)?;
    master_data::run_delete_expect_one_in_tx(&SPEC, &mut tx, user_id, product_id).await?;
    tx.commit().await?;
    Ok("Product deleted successfully".to_string())
}

#[cfg(test)]
#[path = "unit_tests/product.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/product.rs"]
mod latent_audit;

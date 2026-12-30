use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, FromRow};
use crate::api_error::ApiError;
use crate::services::master_data::{self, MasterCrudSpec};
use crate::sql_queries;
use crate::validation;

/// Full description of the Manufacturer master's SQL surface + labels.
/// Fable-5 review #26.
const SPEC: MasterCrudSpec = MasterCrudSpec {
    entity_label: "Manufacturer",
    name_label: "Manufacturer name",
    check_duplicate_for_add_sql: sql_queries::MANUFACTURER_CHECK_DUPLICATE_FOR_ADD,
    check_duplicate_for_update_sql: sql_queries::MANUFACTURER_CHECK_DUPLICATE_FOR_UPDATE,
    delete_sql: sql_queries::MANUFACTURER_DELETE,
};

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Manufacturer {
    pub manufacturer_id: i64,
    pub user_id: i64,
    pub manufacturer_name: String,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AddManufacturerRequest {
    pub manufacturer_name: String,
    pub memo: Option<String>,
    pub is_disabled: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateManufacturerRequest {
    pub manufacturer_name: String,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
}

/// Get all manufacturers for a user
pub async fn get_manufacturers(pool: &SqlitePool, user_id: i64, include_disabled: bool) -> Result<Vec<Manufacturer>, ApiError> {
    let query = if include_disabled {
        sql_queries::MANUFACTURER_GET_ALL_INCLUDING_DISABLED
    } else {
        sql_queries::MANUFACTURER_GET_ALL
    };

    let manufacturers = sqlx::query_as::<_, Manufacturer>(query)
        .bind(user_id)
        .fetch_all(pool)
        .await?;

    Ok(manufacturers)
}

/// Get a single manufacturer by ID. Kept for module tests only after the
/// Fable-5 #26 refactor. See shop.rs::get_shop_by_id for rationale.
#[allow(dead_code)]
pub async fn get_manufacturer_by_id(
    pool: &SqlitePool,
    user_id: i64,
    manufacturer_id: i64,
) -> Result<Option<Manufacturer>, ApiError> {
    master_data::fetch_by_id(pool, sql_queries::MANUFACTURER_GET_BY_ID, user_id, manufacturer_id)
        .await
}

/// Add a new manufacturer
pub async fn add_manufacturer(
    pool: &SqlitePool,
    user_id: i64,
    request: AddManufacturerRequest,
) -> Result<String, ApiError> {
    validation::validate_master_name(SPEC.name_label, &request.manufacturer_name)
        .map_err(ApiError::validation)?;
    validation::validate_memo("Memo", request.memo.as_ref())
        .map_err(ApiError::validation)?;

    master_data::check_duplicate_for_add(&SPEC, pool, user_id, &request.manufacturer_name).await?;

    let display_order = master_data::fetch_next_display_order(
        pool,
        sql_queries::MANUFACTURER_GET_NEXT_DISPLAY_ORDER,
        user_id,
    )
    .await?;

    let is_disabled = request.is_disabled.unwrap_or(0);
    master_data::validate_is_disabled(is_disabled)?;

    // A disabled / logically deleted manufacturer with the same name still
    // holds the UNIQUE slot, so reuse that row instead of inserting
    // (latent-audit M6).
    let revived = sqlx::query(sql_queries::MANUFACTURER_REVIVE_DISABLED_BY_NAME)
        .bind(is_disabled)
        .bind(&request.memo)
        .bind(display_order)
        .bind(user_id)
        .bind(&request.manufacturer_name)
        .execute(pool)
        .await?
        .rows_affected();

    if revived == 0 {
        sqlx::query(sql_queries::MANUFACTURER_INSERT)
            .bind(user_id)
            .bind(&request.manufacturer_name)
            .bind(&request.memo)
            .bind(display_order)
            .bind(is_disabled)
            .execute(pool)
            .await
            .map_err(|e| master_data::map_insert_error(&SPEC, e))?;
    }

    Ok("Manufacturer added successfully".to_string())
}

/// Update a manufacturer
pub async fn update_manufacturer(
    pool: &SqlitePool,
    user_id: i64,
    manufacturer_id: i64,
    request: UpdateManufacturerRequest,
) -> Result<String, ApiError> {
    validation::validate_master_name(SPEC.name_label, &request.manufacturer_name)
        .map_err(ApiError::validation)?;
    validation::validate_memo("Memo", request.memo.as_ref())
        .map_err(ApiError::validation)?;
    master_data::validate_is_disabled(request.is_disabled)?;

    master_data::check_duplicate_for_update(
        &SPEC,
        pool,
        user_id,
        manufacturer_id,
        &request.manufacturer_name,
    )
    .await?;

    // Pre-check + not_found is now derived from `rows_affected` on the
    // UPDATE itself (Fable-5 review #26). See shop.rs::update_shop for
    // rationale.
    let affected = sqlx::query(sql_queries::MANUFACTURER_UPDATE)
        .bind(&request.manufacturer_name)
        .bind(&request.memo)
        .bind(request.display_order)
        .bind(request.is_disabled)
        .bind(user_id)
        .bind(manufacturer_id)
        .execute(pool)
        .await?
        .rows_affected();
    master_data::ensure_update_affected_one(&SPEC, affected)?;

    Ok("Manufacturer updated successfully".to_string())
}

/// Delete a manufacturer. Rejected with `ApiError::in_use("Manufacturer")`
/// when any product row (active or disabled) still points at it via
/// `MANUFACTURER_ID` (see `sql_queries::MANUFACTURER_CHECK_IN_USE`);
/// otherwise the row is removed. Hiding a manufacturer that is still in use
/// is what `IS_DISABLED` is for (latent-audit M7).
pub async fn delete_manufacturer(
    pool: &SqlitePool,
    user_id: i64,
    manufacturer_id: i64,
) -> Result<String, ApiError> {
    // Fable-5 review #14 — same TOCTOU-window closure as
    // `delete_shop` / `delete_product`. Check + delete now share
    // one transaction so a concurrent product insert can never
    // slip between them.
    let mut tx = pool.begin().await?;
    let (in_use,): (i64,) = sqlx::query_as(sql_queries::MANUFACTURER_CHECK_IN_USE)
        .bind(user_id)
        .bind(manufacturer_id)
        .fetch_one(&mut *tx)
        .await?;
    master_data::reject_if_in_use(SPEC.entity_label, in_use)?;
    master_data::run_delete_expect_one_in_tx(&SPEC, &mut tx, user_id, manufacturer_id).await?;
    tx.commit().await?;
    Ok("Manufacturer deleted successfully".to_string())
}

#[cfg(test)]
#[path = "unit_tests/manufacturer.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/manufacturer.rs"]
mod latent_audit;

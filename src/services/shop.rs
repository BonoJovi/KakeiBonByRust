use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, FromRow};
use crate::api_error::ApiError;
use crate::services::master_data::{self, MasterCrudSpec};
use crate::sql_queries;
use crate::validation;

/// Full description of the Shop master's SQL surface + labels. Consumed by
/// the generic `master_data` helpers so the shared prelude (duplicate check
/// + not-found mapping) stays out of this module. Fable-5 review #26.
const SPEC: MasterCrudSpec = MasterCrudSpec {
    entity_label: "Shop",
    name_label: "Shop name",
    check_duplicate_for_add_sql: sql_queries::SHOP_CHECK_DUPLICATE_FOR_ADD,
    check_duplicate_for_update_sql: sql_queries::SHOP_CHECK_DUPLICATE_FOR_UPDATE,
    delete_sql: sql_queries::SHOP_DELETE,
};

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Shop {
    pub shop_id: i64,
    pub user_id: i64,
    pub shop_name: String,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AddShopRequest {
    pub shop_name: String,
    pub memo: Option<String>,
    pub is_disabled: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateShopRequest {
    pub shop_name: String,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
}

/// Get all shops for a user; disabled shops only when `include_disabled`.
pub async fn get_shops(
    pool: &SqlitePool,
    user_id: i64,
    include_disabled: bool,
) -> Result<Vec<Shop>, ApiError> {
    let query = if include_disabled {
        sql_queries::SHOP_GET_ALL_INCLUDING_DISABLED
    } else {
        sql_queries::SHOP_GET_ALL
    };
    let shops = sqlx::query_as::<_, Shop>(query)
        .bind(user_id)
        .fetch_all(pool)
        .await?;
    Ok(shops)
}

/// Get a single shop by ID. No longer called from production paths after
/// the Fable-5 #26 refactor (delete/update now derive not_found from
/// `rows_affected` rather than a pre-check), but kept because the module
/// tests still exercise it as a "did the write actually persist?" probe.
#[allow(dead_code)]
pub async fn get_shop_by_id(
    pool: &SqlitePool,
    user_id: i64,
    shop_id: i64,
) -> Result<Option<Shop>, ApiError> {
    master_data::fetch_by_id(pool, sql_queries::SHOP_GET_BY_ID, user_id, shop_id).await
}

/// Add a new shop
pub async fn add_shop(
    pool: &SqlitePool,
    user_id: i64,
    request: AddShopRequest,
) -> Result<String, ApiError> {
    validation::validate_master_name(SPEC.name_label, &request.shop_name)
        .map_err(ApiError::validation)?;
    validation::validate_memo("Memo", request.memo.as_ref())
        .map_err(ApiError::validation)?;

    master_data::check_duplicate_for_add(&SPEC, pool, user_id, &request.shop_name).await?;

    let display_order = master_data::fetch_next_display_order(
        pool,
        sql_queries::SHOP_GET_NEXT_DISPLAY_ORDER,
        user_id,
    )
    .await?;

    let is_disabled = request.is_disabled.unwrap_or(0);
    master_data::validate_is_disabled(is_disabled)?;

    // A disabled shop with the same name still holds the UNIQUE slot, so
    // bring it back instead of inserting (latent-audit H6).
    let revived = sqlx::query(sql_queries::SHOP_REVIVE_DISABLED_BY_NAME)
        .bind(is_disabled)
        .bind(&request.memo)
        .bind(display_order)
        .bind(user_id)
        .bind(&request.shop_name)
        .execute(pool)
        .await?
        .rows_affected();

    if revived == 0 {
        sqlx::query(sql_queries::SHOP_INSERT)
            .bind(user_id)
            .bind(&request.shop_name)
            .bind(&request.memo)
            .bind(display_order)
            .bind(is_disabled)
            .execute(pool)
            .await
            .map_err(|e| master_data::map_insert_error(&SPEC, e))?;
    }

    Ok("Shop added successfully".to_string())
}

/// Update a shop
pub async fn update_shop(
    pool: &SqlitePool,
    user_id: i64,
    shop_id: i64,
    request: UpdateShopRequest,
) -> Result<String, ApiError> {
    validation::validate_master_name(SPEC.name_label, &request.shop_name)
        .map_err(ApiError::validation)?;
    validation::validate_memo("Memo", request.memo.as_ref())
        .map_err(ApiError::validation)?;
    master_data::validate_is_disabled(request.is_disabled)?;

    master_data::check_duplicate_for_update(&SPEC, pool, user_id, shop_id, &request.shop_name)
        .await?;

    // Pre-check `get_shop_by_id().ok_or(NotFound)?` was removed here
    // (Fable-5 review #26): rows_affected from the UPDATE tells us the
    // same thing in one round-trip instead of two, and it closes the
    // TOCTOU window where the row could vanish between the pre-check
    // and the update. See master_data::ensure_update_affected_one.
    let affected = sqlx::query(sql_queries::SHOP_UPDATE)
        .bind(&request.shop_name)
        .bind(&request.memo)
        .bind(request.display_order)
        .bind(request.is_disabled)
        .bind(user_id)
        .bind(shop_id)
        .execute(pool)
        .await?
        .rows_affected();
    master_data::ensure_update_affected_one(&SPEC, affected)?;

    Ok("Shop updated successfully".to_string())
}

/// Delete a shop. Rejected with `ApiError::in_use("Shop")` when any
/// transaction or recurring rule still names this shop; the frontend
/// surfaces that as the "still in use" toast and steers the user to disable
/// instead. See `sql_queries::SHOP_CHECK_IN_USE` for the exact scope.
/// Otherwise the row is removed (latent-audit M7).
pub async fn delete_shop(
    pool: &SqlitePool,
    user_id: i64,
    shop_id: i64,
) -> Result<String, ApiError> {
    // Fable-5 review #14 — the pre-fix form ran `SHOP_CHECK_IN_USE`
    // and the `IS_DISABLED=1` write on two connections borrowed
    // independently from the pool. Wrap both in a single tx so
    // they're one unit at the connection level. KakeiBonByRust is
    // a single-user Tauri desktop app with no concurrent writers
    // (no `tokio::spawn`, no background importer, single window),
    // so the classical TOCTOU race the bug list describes isn't
    // reachable today; this tx is a defense-in-depth signal that
    // pins check + delete together as one operation, and a
    // prerequisite if a future concurrent-writer path lands (that
    // would also need `BEGIN IMMEDIATE` for full closure — sqlx's
    // default `begin()` opens the tx as `DEFERRED` and SQLite's
    // read snapshot doesn't itself detect a concurrent write to
    // TRANSACTIONS_HEADER between the SELECT and the UPDATE on
    // SHOPS).
    let mut tx = pool.begin().await?;
    let (in_use,): (i64,) = sqlx::query_as(sql_queries::SHOP_CHECK_IN_USE)
        .bind(user_id)
        .bind(shop_id)
        .bind(user_id)
        .bind(shop_id)
        .fetch_one(&mut *tx)
        .await?;
    master_data::reject_if_in_use(SPEC.entity_label, in_use)?;
    master_data::run_delete_expect_one_in_tx(&SPEC, &mut tx, user_id, shop_id).await?;
    tx.commit().await?;
    Ok("Shop deleted successfully".to_string())
}

#[cfg(test)]
#[path = "unit_tests/shop.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/shop.rs"]
mod latent_audit;

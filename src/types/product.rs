//! Enums and data structs of `services/product.rs`.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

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

/// Category of the detail being entered, used to rank product suggestions.
#[derive(Debug, Default, Clone)]
pub struct SuggestCategory {
    pub category1_code: Option<String>,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
}

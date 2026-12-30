//! Enums and data structs of `services/category.rs`.

#[derive(Debug)]
pub enum CategoryError {
    DatabaseError(sqlx::Error),
    DuplicateName(String),
    Validation(String),
    NotFound,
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

//! Enums and data structs of `services/session.rs`.

use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct User {
    pub user_id: i64,
    pub name: String,
    pub role: i64,
}

#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct SessionInfo {
    pub source_screen: Option<String>,
    pub category1_code: Option<String>,
    pub modal_state: Option<String>,
}

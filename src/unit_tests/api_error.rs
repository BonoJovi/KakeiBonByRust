use super::*;

#[test]
fn duplicate_name_carries_lowercased_entity_and_stable_code() {
    let err = ApiError::duplicate_name("Shop");
    assert_eq!(err.code, "duplicate_name");
    assert_eq!(err.entity.as_deref(), Some("shop"));
    assert!(err.message.contains("already exists"));
}

#[test]
fn not_found_carries_lowercased_entity_and_stable_code() {
    let err = ApiError::not_found("Manufacturer");
    assert_eq!(err.code, "not_found");
    assert_eq!(err.entity.as_deref(), Some("manufacturer"));
}

#[test]
fn duplicate_code_carries_lowercased_entity_and_distinct_code() {
    let err = ApiError::duplicate_code("Account");
    assert_eq!(err.code, "duplicate_code");
    assert_ne!(err.code, ApiError::CODE_DUPLICATE_NAME);
    assert_eq!(err.entity.as_deref(), Some("account"));
    assert!(err.message.contains("code already exists"));
}

#[test]
fn admin_protected_carries_lowercased_entity_and_stable_code() {
    let err = ApiError::admin_protected("User");
    assert_eq!(err.code, "admin_protected");
    assert_eq!(err.entity.as_deref(), Some("user"));
    assert!(err.message.contains("Admin"));
}

#[test]
fn in_use_carries_lowercased_entity_and_stable_code() {
    let err = ApiError::in_use("Shop");
    assert_eq!(err.code, "in_use");
    assert_eq!(err.entity.as_deref(), Some("shop"));
    assert!(err.message.contains("still in use"));
}

#[test]
fn last_general_user_has_its_own_code_and_no_entity() {
    let err: ApiError = crate::services::user_management::UserManagementError::LastGeneralUser.into();
    assert_eq!(err.code, ApiError::CODE_LAST_GENERAL_USER);
    assert_eq!(err.code, "last_general_user");
    assert!(err.entity.is_none());
}

#[test]
fn manufacturer_not_found_has_its_own_code() {
    let err = ApiError::manufacturer_not_found();
    assert_eq!(err.code, "manufacturer_not_found");
    assert_eq!(err.entity.as_deref(), Some("manufacturer"));
}

#[test]
fn validation_carries_message_through_and_omits_entity() {
    let err = ApiError::validation("Shop name cannot be empty");
    assert_eq!(err.code, "validation");
    assert_eq!(err.message, "Shop name cannot be empty");
    assert!(err.entity.is_none());
}

#[test]
fn database_from_sqlx_row_not_found() {
    let sqlx_err = sqlx::Error::RowNotFound;
    let err: ApiError = sqlx_err.into();
    assert_eq!(err.code, "database");
    assert!(err.entity.is_none());
}

#[test]
fn serialises_with_snake_case_code_and_optional_entity() {
    let err = ApiError::duplicate_name("Shop");
    let json = serde_json::to_value(&err).unwrap();
    assert_eq!(json["code"], "duplicate_name");
    assert_eq!(json["entity"], "shop");
    assert!(json["message"].as_str().unwrap().contains("Shop"));
}

#[test]
fn serialises_without_entity_key_when_none() {
    let err = ApiError::validation("Password too short");
    let json = serde_json::to_value(&err).unwrap();
    assert!(json.get("entity").is_none());
    assert_eq!(json["code"], "validation");
}

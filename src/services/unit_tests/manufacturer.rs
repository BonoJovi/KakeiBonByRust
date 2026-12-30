use super::*;
use crate::consts;
use crate::test_helpers::database::{init_db, TEST_DB_URL};

async fn setup_test_db() -> SqlitePool {
    let pool = init_db(TEST_DB_URL).await.unwrap();

    // Create USERS table
    sqlx::query(sql_queries::TEST_CREATE_USERS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Create MANUFACTURERS table
    sqlx::query(sql_queries::TEST_MANUFACTURER_CREATE_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // PRODUCTS is created too so MANUFACTURER_CHECK_IN_USE has a table
    // to read against. `delete_manufacturer` runs the guard on every
    // call — including happy paths — so this must exist in every
    // manufacturer-service test.
    sqlx::query(sql_queries::TEST_PRODUCT_CREATE_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Insert test users
    sqlx::query(sql_queries::TEST_INSERT_USER_ADMIN)
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(sql_queries::TEST_INSERT_USER_GENERAL)
        .execute(&pool)
        .await
        .unwrap();

    pool
}

#[tokio::test]
async fn test_add_manufacturer() {
    let pool = setup_test_db().await;

    let request = AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: Some("テストメモ".to_string()),
        is_disabled: None,
    };

    let result = add_manufacturer(&pool, 2, request).await;
    assert!(result.is_ok());

    let manufacturers = get_manufacturers(&pool, 2, false).await.unwrap();
    assert_eq!(manufacturers.len(), 1);
    assert_eq!(manufacturers[0].manufacturer_name, "ニッスイ");
}

#[tokio::test]
async fn test_update_manufacturer() {
    let pool = setup_test_db().await;

    // Add manufacturer first
    let add_request = AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_manufacturer(&pool, 2, add_request).await.unwrap();

    let manufacturers = get_manufacturers(&pool, 2, false).await.unwrap();
    let manufacturer_id = manufacturers[0].manufacturer_id;

    // Update manufacturer
    let update_request = UpdateManufacturerRequest {
        manufacturer_name: "日本水産".to_string(),
        memo: Some("更新後メモ".to_string()),
        display_order: 1,
        is_disabled: 0,
    };

    let result = update_manufacturer(&pool, 2, manufacturer_id, update_request).await;
    assert!(result.is_ok());

    let manufacturer = get_manufacturer_by_id(&pool, 2, manufacturer_id).await.unwrap().unwrap();
    assert_eq!(manufacturer.manufacturer_name, "日本水産");
    assert_eq!(manufacturer.memo, Some("更新後メモ".to_string()));
}

#[tokio::test]
async fn test_delete_manufacturer() {
    let pool = setup_test_db().await;

    // Add manufacturer first
    let request = AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_manufacturer(&pool, 2, request).await.unwrap();

    let manufacturers = get_manufacturers(&pool, 2, false).await.unwrap();
    let manufacturer_id = manufacturers[0].manufacturer_id;

    // Delete manufacturer
    let result = delete_manufacturer(&pool, 2, manufacturer_id).await;
    assert!(result.is_ok());

    // An unused manufacturer is removed, not just hidden (latent-audit M7).
    let manufacturers = get_manufacturers(&pool, 2, true).await.unwrap();
    assert_eq!(manufacturers.len(), 0);
}

/// Latent-audit M7: a disabled manufacturer that nothing uses can still
/// be deleted, which removes the row.
#[tokio::test]
async fn test_delete_disabled_manufacturer_removes_row() {
    let pool = setup_test_db().await;

    add_manufacturer(&pool, 2, AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: Some(1),
    })
    .await
    .unwrap();
    let manufacturer_id = get_manufacturers(&pool, 2, true).await.unwrap()[0].manufacturer_id;

    delete_manufacturer(&pool, 2, manufacturer_id).await.unwrap();

    assert!(get_manufacturers(&pool, 2, true).await.unwrap().is_empty());
}

/// Latent-audit M7: a manufacturer still used by a product cannot be
/// deleted, but it can be disabled; the product keeps showing its name.
#[tokio::test]
async fn test_disable_manufacturer_allowed_while_referenced() {
    let pool = setup_test_db().await;

    add_manufacturer(&pool, 2, AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    })
    .await
    .unwrap();
    let manufacturer_id = get_manufacturers(&pool, 2, false).await.unwrap()[0].manufacturer_id;
    sqlx::query(sql_queries::TEST_INSERT_PRODUCT_WITH_MANUFACTURER)
        .bind(2_i64)
        .bind("サバ缶")
        .bind(manufacturer_id)
        .execute(&pool)
        .await
        .unwrap();

    update_manufacturer(&pool, 2, manufacturer_id, UpdateManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        display_order: 1,
        is_disabled: 1,
    })
    .await
    .unwrap();

    assert!(get_manufacturers(&pool, 2, false).await.unwrap().is_empty());
    let all = get_manufacturers(&pool, 2, true).await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].is_disabled, 1);

    let products = crate::services::product::get_products(&pool, 2, false).await.unwrap();
    assert_eq!(products[0].manufacturer_name.as_deref(), Some("ニッスイ"));
}

#[tokio::test]
async fn test_empty_manufacturer_name_returns_validation_code() {
    let pool = setup_test_db().await;

    let request = AddManufacturerRequest {
        manufacturer_name: "   ".to_string(),
        memo: None,
        is_disabled: None,
    };

    let err = add_manufacturer(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("cannot be empty"));
}

#[tokio::test]
async fn test_add_duplicate_manufacturer_returns_duplicate_name_code() {
    let pool = setup_test_db().await;

    let request1 = AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    };
    let result1 = add_manufacturer(&pool, 2, request1).await;
    assert!(result1.is_ok());

    let request2 = AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: Some("異なるメモ".to_string()),
        is_disabled: None,
    };
    let err = add_manufacturer(&pool, 2, request2).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_DUPLICATE_NAME);
    assert_eq!(err.entity.as_deref(), Some("manufacturer"));
}

#[tokio::test]
async fn test_update_to_duplicate_manufacturer_name_returns_duplicate_name_code() {
    let pool = setup_test_db().await;

    let request1 = AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_manufacturer(&pool, 2, request1).await.unwrap();

    let request2 = AddManufacturerRequest {
        manufacturer_name: "マルハニチロ".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_manufacturer(&pool, 2, request2).await.unwrap();

    let manufacturers = get_manufacturers(&pool, 2, false).await.unwrap();
    let manufacturer_id = manufacturers[1].manufacturer_id;

    let update_request = UpdateManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_manufacturer(&pool, 2, manufacturer_id, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_DUPLICATE_NAME);
}

#[tokio::test]
async fn test_update_missing_manufacturer_returns_not_found_code() {
    let pool = setup_test_db().await;

    let update_request = UpdateManufacturerRequest {
        manufacturer_name: "存在しない".to_string(),
        memo: None,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_manufacturer(&pool, 2, 9999, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("manufacturer"));
}

#[tokio::test]
async fn test_delete_missing_manufacturer_returns_not_found_code() {
    let pool = setup_test_db().await;
    let err = delete_manufacturer(&pool, 2, 9999).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
}

#[tokio::test]
async fn test_delete_manufacturer_rejected_when_referenced_by_product() {
    let pool = setup_test_db().await;

    add_manufacturer(&pool, 2, AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    })
    .await
    .unwrap();
    let manufacturer_id = get_manufacturers(&pool, 2, false).await.unwrap()[0].manufacturer_id;

    sqlx::query(sql_queries::TEST_INSERT_PRODUCT_WITH_MANUFACTURER)
        .bind(2_i64)
        .bind("サバ缶")
        .bind(manufacturer_id)
        .execute(&pool)
        .await
        .unwrap();

    let err = delete_manufacturer(&pool, 2, manufacturer_id).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
    assert_eq!(err.entity.as_deref(), Some("manufacturer"));

    assert_eq!(get_manufacturers(&pool, 2, false).await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_delete_manufacturer_rejected_when_only_disabled_products_reference() {
    let pool = setup_test_db().await;

    add_manufacturer(&pool, 2, AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    })
    .await
    .unwrap();
    let manufacturer_id = get_manufacturers(&pool, 2, false).await.unwrap()[0].manufacturer_id;

    // Even a disabled product still counts — the FK link exists and
    // the products screen still surfaces it under "Show disabled".
    sqlx::query(sql_queries::TEST_INSERT_PRODUCT_WITH_MANUFACTURER_DISABLED)
        .bind(2_i64)
        .bind("旧サバ缶")
        .bind(manufacturer_id)
        .execute(&pool)
        .await
        .unwrap();

    let err = delete_manufacturer(&pool, 2, manufacturer_id).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
}

#[tokio::test]
async fn test_delete_manufacturer_ignores_other_users_references() {
    let pool = setup_test_db().await;

    add_manufacturer(&pool, 2, AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: None,
        is_disabled: None,
    })
    .await
    .unwrap();
    let manufacturer_id = get_manufacturers(&pool, 2, false).await.unwrap()[0].manufacturer_id;

    // User 1 uses the same manufacturer_id (cross-user id collision
    // is possible on AUTOINCREMENT); user 2's delete must still succeed.
    sqlx::query(sql_queries::TEST_INSERT_PRODUCT_WITH_MANUFACTURER)
        .bind(1_i64)
        .bind("他ユーザ商品")
        .bind(manufacturer_id)
        .execute(&pool)
        .await
        .unwrap();

    assert!(delete_manufacturer(&pool, 2, manufacturer_id).await.is_ok());
}

#[tokio::test]
async fn test_update_same_manufacturer_name() {
    let pool = setup_test_db().await;

    // Add manufacturer
    let request = AddManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: Some("元のメモ".to_string()),
        is_disabled: None,
    };
    add_manufacturer(&pool, 2, request).await.unwrap();

    let manufacturers = get_manufacturers(&pool, 2, false).await.unwrap();
    let manufacturer_id = manufacturers[0].manufacturer_id;

    // Update with same name (should succeed)
    let update_request = UpdateManufacturerRequest {
        manufacturer_name: "ニッスイ".to_string(),
        memo: Some("新しいメモ".to_string()),
        display_order: 1,
        is_disabled: 0,
    };
    let result = update_manufacturer(&pool, 2, manufacturer_id, update_request).await;
    assert!(result.is_ok());

    // Verify memo was updated
    let manufacturer = get_manufacturer_by_id(&pool, 2, manufacturer_id).await.unwrap().unwrap();
    assert_eq!(manufacturer.memo, Some("新しいメモ".to_string()));
}

// Issue #37 Phase 2-3 — bounded-field length checks must count
// characters (not bytes). Japanese is 3 bytes per char in UTF-8.

#[tokio::test]
async fn test_add_manufacturer_accepts_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let request = AddManufacturerRequest {
        manufacturer_name: "あ".repeat(consts::MAX_NAME_LEN),
        memo: None,
        is_disabled: None,
    };
    let result = add_manufacturer(&pool, 2, request).await;
    assert!(result.is_ok(), "expected MAX_NAME_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_add_manufacturer_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let request = AddManufacturerRequest {
        manufacturer_name: "あ".repeat(consts::MAX_NAME_LEN + 1),
        memo: None,
        is_disabled: None,
    };
    let err = add_manufacturer(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

#[tokio::test]
async fn test_add_manufacturer_accepts_max_chars_of_multibyte_memo() {
    let pool = setup_test_db().await;

    let request = AddManufacturerRequest {
        manufacturer_name: "メーカー".to_string(),
        memo: Some("メ".repeat(consts::MAX_MEMO_LEN)),
        is_disabled: None,
    };
    let result = add_manufacturer(&pool, 2, request).await;
    assert!(result.is_ok(), "expected MAX_MEMO_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_add_manufacturer_rejects_over_max_chars_of_multibyte_memo() {
    let pool = setup_test_db().await;

    let request = AddManufacturerRequest {
        manufacturer_name: "メーカー".to_string(),
        memo: Some("メ".repeat(consts::MAX_MEMO_LEN + 1)),
        is_disabled: None,
    };
    let err = add_manufacturer(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_MEMO_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

#[tokio::test]
async fn test_update_manufacturer_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let add_request = AddManufacturerRequest {
        manufacturer_name: "メーカー".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_manufacturer(&pool, 2, add_request).await.unwrap();
    let manufacturers = get_manufacturers(&pool, 2, false).await.unwrap();
    let manufacturer_id = manufacturers[0].manufacturer_id;

    let update_request = UpdateManufacturerRequest {
        manufacturer_name: "あ".repeat(consts::MAX_NAME_LEN + 1),
        memo: None,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_manufacturer(&pool, 2, manufacturer_id, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

#[tokio::test]
async fn test_update_manufacturer_rejects_over_max_chars_of_multibyte_memo() {
    let pool = setup_test_db().await;

    let add_request = AddManufacturerRequest {
        manufacturer_name: "メーカー".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_manufacturer(&pool, 2, add_request).await.unwrap();
    let manufacturers = get_manufacturers(&pool, 2, false).await.unwrap();
    let manufacturer_id = manufacturers[0].manufacturer_id;

    let update_request = UpdateManufacturerRequest {
        manufacturer_name: "メーカー".to_string(),
        memo: Some("メ".repeat(consts::MAX_MEMO_LEN + 1)),
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_manufacturer(&pool, 2, manufacturer_id, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_MEMO_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

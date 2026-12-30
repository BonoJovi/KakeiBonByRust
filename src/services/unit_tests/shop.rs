use super::*;
use crate::consts;
use crate::test_helpers::database::{init_db, TEST_DB_URL};

async fn setup_test_db() -> SqlitePool {
    let pool = init_db(TEST_DB_URL).await.unwrap();

    sqlx::query(sql_queries::TEST_CREATE_USERS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(sql_queries::TEST_SHOP_CREATE_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // TRANSACTIONS_HEADER / RECURRING_RULES so SHOP_CHECK_IN_USE has
    // tables to read against. `delete_shop` runs the guard on every
    // call — including happy paths — so these must exist in every
    // shop-service test.
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(sql_queries::TEST_CREATE_RECURRING_RULES_MINIMAL)
        .execute(&pool)
        .await
        .unwrap();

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
async fn test_add_shop() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: Some("テストメモ".to_string()),
        is_disabled: None,
    };

    let result = add_shop(&pool, 2, request).await;
    assert!(result.is_ok());

    let shops = get_shops(&pool, 2, false).await.unwrap();
    assert_eq!(shops.len(), 1);
    assert_eq!(shops[0].shop_name, "イオン新宿店");
}

#[tokio::test]
async fn test_update_shop() {
    let pool = setup_test_db().await;

    let add_request = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, add_request).await.unwrap();

    let shops = get_shops(&pool, 2, false).await.unwrap();
    let shop_id = shops[0].shop_id;

    let update_request = UpdateShopRequest {
        shop_name: "イオン祇園店".to_string(),
        memo: Some("更新後メモ".to_string()),
        display_order: 1,
        is_disabled: 0,
    };

    let result = update_shop(&pool, 2, shop_id, update_request).await;
    assert!(result.is_ok());

    let shop = get_shop_by_id(&pool, 2, shop_id).await.unwrap().unwrap();
    assert_eq!(shop.shop_name, "イオン祇園店");
    assert_eq!(shop.memo, Some("更新後メモ".to_string()));
}

#[tokio::test]
async fn test_delete_shop() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, request).await.unwrap();

    let shops = get_shops(&pool, 2, false).await.unwrap();
    let shop_id = shops[0].shop_id;

    let result = delete_shop(&pool, 2, shop_id).await;
    assert!(result.is_ok());

    // An unused shop is removed, not just hidden (latent-audit M7).
    let shops = get_shops(&pool, 2, true).await.unwrap();
    assert_eq!(shops.len(), 0);
}

/// Latent-audit M7: a disabled shop that nothing uses can still be
/// deleted, which removes the row.
#[tokio::test]
async fn test_delete_disabled_shop_removes_row() {
    let pool = setup_test_db().await;

    add_shop(&pool, 2, AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: Some(1),
    })
    .await
    .unwrap();
    assert!(get_shops(&pool, 2, false).await.unwrap().is_empty());
    let shop_id = get_shops(&pool, 2, true).await.unwrap()[0].shop_id;

    delete_shop(&pool, 2, shop_id).await.unwrap();

    assert!(get_shops(&pool, 2, true).await.unwrap().is_empty());
}

/// The disabled flag only accepts 0 or 1, on add and on update.
#[tokio::test]
async fn test_shop_is_disabled_must_be_zero_or_one() {
    let pool = setup_test_db().await;

    let err = add_shop(&pool, 2, AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: Some(2),
    })
    .await
    .unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(get_shops(&pool, 2, true).await.unwrap().is_empty());

    add_shop(&pool, 2, AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    })
    .await
    .unwrap();
    let shop_id = get_shops(&pool, 2, false).await.unwrap()[0].shop_id;
    let err = update_shop(&pool, 2, shop_id, UpdateShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        display_order: 1,
        is_disabled: -1,
    })
    .await
    .unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert_eq!(get_shops(&pool, 2, false).await.unwrap().len(), 1);
}

/// Latent-audit M7: a shop still named by a transaction cannot be
/// deleted, but it can be disabled, and enabled again.
#[tokio::test]
async fn test_disable_shop_allowed_while_referenced() {
    let pool = setup_test_db().await;

    add_shop(&pool, 2, AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    })
    .await
    .unwrap();
    let shop_id = get_shops(&pool, 2, false).await.unwrap()[0].shop_id;
    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_SHOP_REF)
        .bind(2_i64)
        .bind(shop_id)
        .execute(&pool)
        .await
        .unwrap();

    let set_disabled = |is_disabled| UpdateShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        display_order: 1,
        is_disabled,
    };
    update_shop(&pool, 2, shop_id, set_disabled(1)).await.unwrap();
    assert!(get_shops(&pool, 2, false).await.unwrap().is_empty());
    let all = get_shops(&pool, 2, true).await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].is_disabled, 1);

    update_shop(&pool, 2, shop_id, set_disabled(0)).await.unwrap();
    assert_eq!(get_shops(&pool, 2, false).await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_empty_shop_name_returns_validation_code() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "   ".to_string(),
        memo: None,
        is_disabled: None,
    };

    let err = add_shop(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("cannot be empty"));
}

#[tokio::test]
async fn test_add_duplicate_shop_returns_duplicate_name_code() {
    let pool = setup_test_db().await;

    let request1 = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, request1).await.unwrap();

    let request2 = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: Some("異なるメモ".to_string()),
        is_disabled: None,
    };
    let err = add_shop(&pool, 2, request2).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_DUPLICATE_NAME);
    assert_eq!(err.entity.as_deref(), Some("shop"));
}

#[tokio::test]
async fn test_update_to_duplicate_shop_name_returns_duplicate_name_code() {
    let pool = setup_test_db().await;

    let request1 = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, request1).await.unwrap();

    let request2 = AddShopRequest {
        shop_name: "セブンイレブン".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, request2).await.unwrap();

    let shops = get_shops(&pool, 2, false).await.unwrap();
    let shop_id = shops[1].shop_id;

    let update_request = UpdateShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_shop(&pool, 2, shop_id, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_DUPLICATE_NAME);
}

#[tokio::test]
async fn test_update_missing_shop_returns_not_found_code() {
    let pool = setup_test_db().await;

    let update_request = UpdateShopRequest {
        shop_name: "存在しない".to_string(),
        memo: None,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_shop(&pool, 2, 9999, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("shop"));
}

#[tokio::test]
async fn test_delete_missing_shop_returns_not_found_code() {
    let pool = setup_test_db().await;
    let err = delete_shop(&pool, 2, 9999).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
}

#[tokio::test]
async fn test_delete_shop_rejected_when_referenced_by_transaction() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, request).await.unwrap();
    let shop_id = get_shops(&pool, 2, false).await.unwrap()[0].shop_id;

    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_SHOP_REF)
        .bind(2_i64)
        .bind(shop_id)
        .execute(&pool)
        .await
        .unwrap();

    let err = delete_shop(&pool, 2, shop_id).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
    assert_eq!(err.entity.as_deref(), Some("shop"));

    // Shop still visible — the guard aborted before the delete.
    assert_eq!(get_shops(&pool, 2, false).await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_delete_shop_rejected_when_referenced_by_recurring_rule() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, request).await.unwrap();
    let shop_id = get_shops(&pool, 2, false).await.unwrap()[0].shop_id;

    sqlx::query(sql_queries::TEST_INSERT_RECURRING_RULES_SHOP_REF)
        .bind(2_i64)
        .bind(shop_id)
        .execute(&pool)
        .await
        .unwrap();

    let err = delete_shop(&pool, 2, shop_id).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
}

#[tokio::test]
async fn test_delete_shop_ignores_other_users_references() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, request).await.unwrap();
    let shop_id = get_shops(&pool, 2, false).await.unwrap()[0].shop_id;

    // Reference belongs to user 1, so user 2's delete must succeed.
    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_SHOP_REF)
        .bind(1_i64)
        .bind(shop_id)
        .execute(&pool)
        .await
        .unwrap();

    let result = delete_shop(&pool, 2, shop_id).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_update_same_shop_name() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: Some("元のメモ".to_string()),
        is_disabled: None,
    };
    add_shop(&pool, 2, request).await.unwrap();

    let shops = get_shops(&pool, 2, false).await.unwrap();
    let shop_id = shops[0].shop_id;

    let update_request = UpdateShopRequest {
        shop_name: "イオン新宿店".to_string(),
        memo: Some("新しいメモ".to_string()),
        display_order: 1,
        is_disabled: 0,
    };
    let result = update_shop(&pool, 2, shop_id, update_request).await;
    assert!(result.is_ok());

    let shop = get_shop_by_id(&pool, 2, shop_id).await.unwrap().unwrap();
    assert_eq!(shop.memo, Some("新しいメモ".to_string()));
}

// Issue #37 Phase 2-2 — bounded-field length checks must count
// characters (not bytes). Japanese is 3 bytes per char in UTF-8.

#[tokio::test]
async fn test_add_shop_accepts_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "あ".repeat(consts::MAX_NAME_LEN),
        memo: None,
        is_disabled: None,
    };
    let result = add_shop(&pool, 2, request).await;
    assert!(result.is_ok(), "expected MAX_NAME_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_add_shop_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "あ".repeat(consts::MAX_NAME_LEN + 1),
        memo: None,
        is_disabled: None,
    };
    let err = add_shop(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

#[tokio::test]
async fn test_add_shop_accepts_max_chars_of_multibyte_memo() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "店".to_string(),
        memo: Some("メ".repeat(consts::MAX_MEMO_LEN)),
        is_disabled: None,
    };
    let result = add_shop(&pool, 2, request).await;
    assert!(result.is_ok(), "expected MAX_MEMO_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_add_shop_rejects_over_max_chars_of_multibyte_memo() {
    let pool = setup_test_db().await;

    let request = AddShopRequest {
        shop_name: "店".to_string(),
        memo: Some("メ".repeat(consts::MAX_MEMO_LEN + 1)),
        is_disabled: None,
    };
    let err = add_shop(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_MEMO_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

#[tokio::test]
async fn test_update_shop_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let add_request = AddShopRequest {
        shop_name: "店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, add_request).await.unwrap();
    let shops = get_shops(&pool, 2, false).await.unwrap();
    let shop_id = shops[0].shop_id;

    let update_request = UpdateShopRequest {
        shop_name: "あ".repeat(consts::MAX_NAME_LEN + 1),
        memo: None,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_shop(&pool, 2, shop_id, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

#[tokio::test]
async fn test_update_shop_rejects_over_max_chars_of_multibyte_memo() {
    let pool = setup_test_db().await;

    let add_request = AddShopRequest {
        shop_name: "店".to_string(),
        memo: None,
        is_disabled: None,
    };
    add_shop(&pool, 2, add_request).await.unwrap();
    let shops = get_shops(&pool, 2, false).await.unwrap();
    let shop_id = shops[0].shop_id;

    let update_request = UpdateShopRequest {
        shop_name: "店".to_string(),
        memo: Some("メ".repeat(consts::MAX_MEMO_LEN + 1)),
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_shop(&pool, 2, shop_id, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_MEMO_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

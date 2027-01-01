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

    // Create ACCOUNT_TEMPLATES table
    sqlx::query(sql_queries::TEST_ACCOUNT_CREATE_TEMPLATES_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Create ACCOUNTS table
    sqlx::query(sql_queries::TEST_ACCOUNT_CREATE_ACCOUNTS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // TRANSACTIONS_HEADER / RECURRING_RULES so ACCOUNT_CHECK_IN_USE
    // has tables to read against. `delete_account` runs the guard on
    // every call — including the "not in use" happy paths — so these
    // must exist in every account-service test.
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(sql_queries::TEST_CREATE_RECURRING_RULES_MINIMAL)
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

    // Insert account templates
    sqlx::query(sql_queries::TEST_ACCOUNT_INSERT_TEMPLATES)
        .execute(&pool)
        .await
        .unwrap();

    pool
}

#[tokio::test]
async fn test_add_account() {
    let pool = setup_test_db().await;

    let request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Test Account".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 10000,
        is_disabled: None,
    };

    let result = add_account(&pool, 2, request).await;
    assert!(result.is_ok());

    let accounts = get_accounts(&pool, 2, false).await.unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].account_code, "TEST");
}

#[tokio::test]
async fn test_update_account() {
    let pool = setup_test_db().await;

    // Add account first
    let add_request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Test Account".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 10000,
        is_disabled: None,
    };
    add_account(&pool, 2, add_request).await.unwrap();

    // Update account
    let update_request = UpdateAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Updated Account".to_string(),
        template_code: "CASH".to_string(),
        initial_balance: 20000,
        display_order: 1,
        is_disabled: 0,
    };

    let result = update_account(&pool, 2, update_request).await;
    assert!(result.is_ok());

    let account = get_account_by_code(&pool, 2, "TEST").await.unwrap().unwrap();
    assert_eq!(account.account_name, "Updated Account");
    assert_eq!(account.initial_balance, 20000);
}

#[tokio::test]
async fn test_delete_account() {
    let pool = setup_test_db().await;

    // Add account first
    let request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Test Account".to_string(),
        template_code: "CASH".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    add_account(&pool, 2, request).await.unwrap();

    // Delete account
    let result = delete_account(&pool, 2, "TEST").await;
    assert!(result.is_ok());

    // An unused account is removed, not just hidden (latent-audit M7).
    let accounts = get_accounts(&pool, 2, true).await.unwrap();
    assert_eq!(accounts.len(), 0);
}

/// Latent-audit M7: a disabled account that nothing uses can still be
/// deleted, which removes the row.
#[tokio::test]
async fn test_delete_disabled_account_removes_row() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;
    set_account_disabled(&pool, "CASH", 1).await;

    delete_account(&pool, 2, "CASH").await.unwrap();

    assert!(get_accounts(&pool, 2, true).await.unwrap().is_empty());
}

/// Latent-audit M7: an account still used by a transaction cannot be
/// deleted, but it can be disabled and enabled again.
#[tokio::test]
async fn test_disable_account_allowed_while_referenced() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;
    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_ACCOUNT_REF)
        .bind(2_i64)
        .bind("CASH")
        .bind("BANK")
        .execute(&pool)
        .await
        .unwrap();

    set_account_disabled(&pool, "CASH", 1).await;
    assert!(get_accounts(&pool, 2, false).await.unwrap().is_empty());
    assert_eq!(get_accounts(&pool, 2, true).await.unwrap()[0].is_disabled, 1);

    set_account_disabled(&pool, "CASH", 0).await;
    assert_eq!(get_accounts(&pool, 2, false).await.unwrap().len(), 1);
}

/// The disabled flag only accepts 0 or 1, on add and on update.
#[tokio::test]
async fn test_account_is_disabled_must_be_zero_or_one() {
    let pool = setup_test_db().await;

    let err = add_account(&pool, 2, AddAccountRequest {
        account_code: "CASH".to_string(),
        account_name: "Cash".to_string(),
        template_code: "CASH".to_string(),
        initial_balance: 0,
        is_disabled: Some(2),
    })
    .await
    .unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);

    add_test_account(&pool, "CASH", 0).await;
    let err = update_account(&pool, 2, UpdateAccountRequest {
        account_code: "CASH".to_string(),
        account_name: "Cash".to_string(),
        template_code: "CASH".to_string(),
        initial_balance: 0,
        display_order: 1,
        is_disabled: -1,
    })
    .await
    .unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert_eq!(get_accounts(&pool, 2, false).await.unwrap().len(), 1);
}

/// The NONE ("unspecified") account backs every transaction side without
/// an account (through a foreign key), so it cannot be added, edited,
/// disabled or deleted through the account commands.
#[tokio::test]
async fn test_none_account_cannot_be_changed() {
    let pool = setup_test_db().await;

    let err = add_account(&pool, 2, AddAccountRequest {
        account_code: "none".to_string(),
        account_name: "Unspecified".to_string(),
        template_code: "CASH".to_string(),
        initial_balance: 0,
        is_disabled: None,
    })
    .await
    .unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);

    let err = update_account(&pool, 2, UpdateAccountRequest {
        account_code: "NONE".to_string(),
        account_name: "Unspecified".to_string(),
        template_code: "CASH".to_string(),
        initial_balance: 0,
        display_order: 1,
        is_disabled: 1,
    })
    .await
    .unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);

    let err = delete_account(&pool, 2, " none ").await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
}

#[tokio::test]
async fn test_duplicate_code() {
    let pool = setup_test_db().await;

    let request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Test Account".to_string(),
        template_code: "CASH".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };

    // Add first time - should succeed
    add_account(&pool, 2, request.clone()).await.unwrap();

    // Add second time - should fail with duplicate_code (not duplicate_name)
    let err = add_account(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_DUPLICATE_CODE);
    assert_eq!(err.entity.as_deref(), Some("account"));
}

// Issue #37 Phase 2-3 — bounded-field length checks must count
// characters (not bytes). Japanese is 3 bytes per char in UTF-8.

#[tokio::test]
async fn test_add_account_accepts_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "あ".repeat(consts::MAX_NAME_LEN),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    let result = add_account(&pool, 2, request).await;
    assert!(result.is_ok(), "expected MAX_NAME_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_add_account_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "あ".repeat(consts::MAX_NAME_LEN + 1),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    let err = add_account(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

// The account code is limited to MAX_ACCOUNT_CODE_LEN characters on add
// (ACCOUNTS.ACCOUNT_CODE is VARCHAR(50), which SQLite does not enforce).
// The code cannot be changed after it is saved, so update_account does
// not check it, and an existing longer code stays editable.

fn add_request_with_code(code: String) -> AddAccountRequest {
    AddAccountRequest {
        account_code: code,
        account_name: "Test".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    }
}

#[tokio::test]
async fn test_add_account_accepts_max_chars_code() {
    let pool = setup_test_db().await;

    let code = "A".repeat(consts::MAX_ACCOUNT_CODE_LEN);
    let result = add_account(&pool, 2, add_request_with_code(code.clone())).await;
    assert!(result.is_ok(), "expected a MAX_ACCOUNT_CODE_LEN code to be accepted: {:?}", result.err());
    assert!(get_account_by_code(&pool, 2, &code).await.unwrap().is_some());
}

#[tokio::test]
async fn test_add_account_rejects_over_max_chars_code() {
    let pool = setup_test_db().await;

    let code = "A".repeat(consts::MAX_ACCOUNT_CODE_LEN + 1);
    let err = add_account(&pool, 2, add_request_with_code(code.clone())).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_ACCOUNT_CODE_LEN.to_string()),
        "error should reference the limit: {}", err.message);
    assert!(get_account_by_code(&pool, 2, &code).await.unwrap().is_none(),
        "a rejected code must not be saved");
}

#[tokio::test]
async fn test_add_account_code_limit_counts_chars_not_bytes() {
    let pool = setup_test_db().await;

    // 50 multibyte characters are 150 bytes in UTF-8.
    let result = add_account(&pool, 2, add_request_with_code("あ".repeat(consts::MAX_ACCOUNT_CODE_LEN))).await;
    assert!(result.is_ok(), "expected MAX_ACCOUNT_CODE_LEN multibyte chars to be accepted: {:?}", result.err());

    let err = add_account(&pool, 2, add_request_with_code("い".repeat(consts::MAX_ACCOUNT_CODE_LEN + 1)))
        .await
        .unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
}

#[tokio::test]
async fn test_add_account_code_limit_applies_after_trim() {
    let pool = setup_test_db().await;

    // Surrounding spaces are trimmed before the count, as before saving.
    let code = format!("  {}  ", "A".repeat(consts::MAX_ACCOUNT_CODE_LEN));
    let result = add_account(&pool, 2, add_request_with_code(code)).await;
    assert!(result.is_ok(), "expected the trimmed code to be counted: {:?}", result.err());
}

#[tokio::test]
async fn test_update_account_keeps_existing_over_limit_code() {
    let pool = setup_test_db().await;

    // A code saved before the limit existed.
    let long_code = "A".repeat(300);
    sqlx::query(sql_queries::ACCOUNT_UPSERT)
        .bind(2_i64)
        .bind(&long_code)
        .bind("Old")
        .bind("BANK")
        .bind(0_i64)
        .bind(1_i64)
        .bind(0_i64)
        .execute(&pool)
        .await
        .unwrap();

    let update_request = UpdateAccountRequest {
        account_code: long_code.clone(),
        account_name: "Renamed".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        display_order: 1,
        is_disabled: 0,
    };
    let result = update_account(&pool, 2, update_request).await;
    assert!(result.is_ok(), "an existing over-limit code must stay editable: {:?}", result.err());
    let saved = get_account_by_code(&pool, 2, &long_code).await.unwrap().unwrap();
    assert_eq!(saved.account_name, "Renamed");
}

#[tokio::test]
async fn test_update_account_accepts_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let add_request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Test".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    add_account(&pool, 2, add_request).await.unwrap();

    let update_request = UpdateAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "あ".repeat(consts::MAX_NAME_LEN),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        display_order: 1,
        is_disabled: 0,
    };
    let result = update_account(&pool, 2, update_request).await;
    assert!(result.is_ok(), "expected MAX_NAME_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_update_account_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;

    let add_request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Test".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    add_account(&pool, 2, add_request).await.unwrap();

    let update_request = UpdateAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "あ".repeat(consts::MAX_NAME_LEN + 1),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_account(&pool, 2, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", err.message);
}

/// Fable-5 review #16 — `add_account` used to call
/// `validate_max_chars` only, letting an empty (or all-whitespace)
/// account name through when the request skipped the frontend guard
/// at `account-management.js:286-288` (e.g. a direct `invoke` call).
/// Shop / Manufacturer / Product already use `validate_master_name`,
/// which bundles the non-empty check; this test locks the same
/// behaviour in for accounts.
#[tokio::test]
async fn test_add_account_rejects_empty_name() {
    let pool = setup_test_db().await;

    let request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: String::new(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    let err = add_account(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("cannot be empty"), "unexpected error: {}", err.message);
}

#[tokio::test]
async fn test_add_account_rejects_whitespace_only_name() {
    let pool = setup_test_db().await;

    let request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "   \t\n".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    let err = add_account(&pool, 2, request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("cannot be empty"), "unexpected error: {}", err.message);
}

#[tokio::test]
async fn test_update_account_rejects_empty_name() {
    let pool = setup_test_db().await;

    let add_request = AddAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "Test".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        is_disabled: None,
    };
    add_account(&pool, 2, add_request).await.unwrap();

    let update_request = UpdateAccountRequest {
        account_code: "TEST".to_string(),
        account_name: "   ".to_string(),
        template_code: "BANK".to_string(),
        initial_balance: 0,
        display_order: 1,
        is_disabled: 0,
    };
    let err = update_account(&pool, 2, update_request).await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("cannot be empty"), "unexpected error: {}", err.message);
}

async fn add_test_account(pool: &SqlitePool, code: &str, initial_balance: i64) {
    let request = AddAccountRequest {
        account_code: code.to_string(),
        account_name: format!("{} account", code),
        template_code: "CASH".to_string(),
        initial_balance,
        is_disabled: None,
    };
    add_account(pool, 2, request).await.unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_header(
    pool: &SqlitePool,
    category1: &str,
    from_account: &str,
    to_account: &str,
    date: &str,
    amount: i64,
    is_scheduled: i64,
) {
    sqlx::query(sql_queries::TEST_ACCOUNT_INSERT_HEADER)
        .bind(2_i64)
        .bind(category1)
        .bind(from_account)
        .bind(to_account)
        .bind(date)
        .bind(amount)
        .bind(is_scheduled)
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_get_account_templates_ordered_by_display_order() {
    let pool = setup_test_db().await;

    let templates = get_account_templates(&pool).await.unwrap();

    let codes: Vec<&str> = templates.iter().map(|t| t.template_code.as_str()).collect();
    assert_eq!(codes, vec!["CASH", "BANK"]);
}

#[tokio::test]
async fn test_get_account_by_code_returns_none_when_missing() {
    let pool = setup_test_db().await;

    let account = get_account_by_code(&pool, 2, "MISSING").await.unwrap();

    assert!(account.is_none());
}

/// Disable an account through the edit form's "disabled" checkbox.
async fn set_account_disabled(pool: &SqlitePool, code: &str, is_disabled: i64) {
    let account = get_account_by_code(pool, 2, code).await.unwrap().unwrap();
    update_account(pool, 2, UpdateAccountRequest {
        account_code: code.to_string(),
        account_name: account.account_name,
        template_code: account.template_code,
        initial_balance: account.initial_balance,
        display_order: account.display_order,
        is_disabled,
    })
    .await
    .unwrap();
}

/// Latent-audit M4: every user, the admin included, lists only their own
/// accounts.
#[tokio::test]
async fn test_get_accounts_lists_only_own_accounts() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;
    add_account(
        &pool,
        1,
        AddAccountRequest {
            account_code: "ADMIN".to_string(),
            account_name: "Admin account".to_string(),
            template_code: "BANK".to_string(),
            initial_balance: 0,
            is_disabled: None,
        },
    )
    .await
    .unwrap();

    let admin = get_accounts(&pool, 1, true).await.unwrap();
    assert_eq!(admin.len(), 1);
    assert_eq!(admin[0].account_code, "ADMIN");
    let user = get_accounts(&pool, 2, true).await.unwrap();
    assert_eq!(user.len(), 1);
    assert_eq!(user[0].account_code, "CASH");
}

/// Latent-audit M7: disabled accounts are listed only on request.
#[tokio::test]
async fn test_get_accounts_include_disabled() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;
    set_account_disabled(&pool, "CASH", 1).await;

    assert!(get_accounts(&pool, 2, false).await.unwrap().is_empty());
    let all = get_accounts(&pool, 2, true).await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].is_disabled, 1);
}

#[tokio::test]
async fn test_add_account_normalizes_code_to_uppercase() {
    let pool = setup_test_db().await;

    add_account(
        &pool,
        2,
        AddAccountRequest {
            account_code: "  cash  ".to_string(),
            account_name: "Cash".to_string(),
            template_code: "CASH".to_string(),
            initial_balance: 0,
            is_disabled: None,
        },
    )
    .await
    .unwrap();

    assert!(get_account_by_code(&pool, 2, "CASH").await.unwrap().is_some());
}

#[tokio::test]
async fn test_add_account_rejects_blank_code() {
    let pool = setup_test_db().await;

    let err = add_account(
        &pool,
        2,
        AddAccountRequest {
            account_code: "   ".to_string(),
            account_name: "Cash".to_string(),
            template_code: "CASH".to_string(),
            initial_balance: 0,
            is_disabled: None,
        },
    )
    .await
    .unwrap_err();

    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("empty"), "unexpected error: {}", err.message);
}

#[tokio::test]
async fn test_add_account_reactivates_disabled_account() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 1000).await;
    set_account_disabled(&pool, "CASH", 1).await;

    add_test_account(&pool, "CASH", 2000).await;

    let is_disabled: i64 = sqlx::query_scalar(sql_queries::TEST_ACCOUNT_GET_IS_DISABLED)
        .bind(2_i64)
        .bind("CASH")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(is_disabled, 0, "re-adding should reactivate the account");
    assert_eq!(get_accounts(&pool, 2, false).await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_update_account_rejects_unknown_code() {
    let pool = setup_test_db().await;

    let err = update_account(
        &pool,
        2,
        UpdateAccountRequest {
            account_code: "MISSING".to_string(),
            account_name: "Missing".to_string(),
            template_code: "CASH".to_string(),
            initial_balance: 0,
            display_order: 1,
            is_disabled: 0,
        },
    )
    .await
    .unwrap_err();

    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("account"));
}

#[tokio::test]
async fn test_delete_account_rejects_unknown_code() {
    let pool = setup_test_db().await;

    let err = delete_account(&pool, 2, "MISSING").await.unwrap_err();

    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("account"));
}

// Post-migration ApiError contract locks: the two "target vanished"
// paths must return `code=not_found` with `entity="account"` so the
// JS `mapMasterErrorCode` classifier routes them to
// `account_mgmt.not_found` instead of the generic failure branch.
#[tokio::test]
async fn test_update_account_not_found_has_stable_code_and_entity() {
    let pool = setup_test_db().await;

    let err = update_account(
        &pool,
        2,
        UpdateAccountRequest {
            account_code: "MISSING".to_string(),
            account_name: "Missing".to_string(),
            template_code: "CASH".to_string(),
            initial_balance: 0,
            display_order: 1,
            is_disabled: 0,
        },
    )
    .await
    .unwrap_err();

    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("account"));
}

#[tokio::test]
async fn test_delete_account_not_found_has_stable_code_and_entity() {
    let pool = setup_test_db().await;
    let err = delete_account(&pool, 2, "MISSING").await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("account"));
}

#[tokio::test]
async fn test_delete_account_rejected_when_referenced_as_from_account() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;

    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_ACCOUNT_REF)
        .bind(2_i64)
        .bind("CASH")
        .bind("BANK")
        .execute(&pool)
        .await
        .unwrap();

    let err = delete_account(&pool, 2, "CASH").await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
    assert_eq!(err.entity.as_deref(), Some("account"));

    assert_eq!(get_accounts(&pool, 2, false).await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_delete_account_rejected_when_referenced_as_to_account() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;

    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_ACCOUNT_REF)
        .bind(2_i64)
        .bind("BANK")
        .bind("CASH")
        .execute(&pool)
        .await
        .unwrap();

    let err = delete_account(&pool, 2, "CASH").await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
}

#[tokio::test]
async fn test_delete_account_rejected_when_referenced_by_recurring_rule() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;

    sqlx::query(sql_queries::TEST_INSERT_RECURRING_RULES_ACCOUNT_REF)
        .bind(2_i64)
        .bind("CASH")
        .bind("BANK")
        .execute(&pool)
        .await
        .unwrap();

    let err = delete_account(&pool, 2, "CASH").await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
}

#[tokio::test]
async fn test_delete_account_ignores_other_users_references() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;

    // User 1's transaction references the same code, but user 2's
    // delete must succeed — codes are scoped by user.
    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_ACCOUNT_REF)
        .bind(1_i64)
        .bind("CASH")
        .bind("BANK")
        .execute(&pool)
        .await
        .unwrap();

    assert!(delete_account(&pool, 2, "CASH").await.is_ok());
}

#[tokio::test]
async fn test_delete_account_normalizes_input_before_in_use_check() {
    let pool = setup_test_db().await;
    add_test_account(&pool, "CASH", 0).await;

    sqlx::query(sql_queries::TEST_INSERT_TRANSACTIONS_HEADER_ACCOUNT_REF)
        .bind(2_i64)
        .bind("CASH")
        .bind("BANK")
        .execute(&pool)
        .await
        .unwrap();

    // Lower-case + spacing is normalised on the way in — the guard
    // still sees CASH in the DB and blocks the delete.
    let err = delete_account(&pool, 2, "  cash  ").await.unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
}

#[tokio::test]
async fn test_initialize_none_account_is_idempotent() {
    let pool = setup_test_db().await;
    sqlx::query(sql_queries::TEST_ACCOUNT_INSERT_NONE_TEMPLATE)
        .execute(&pool)
        .await
        .unwrap();

    initialize_none_account(&pool, 2).await.unwrap();
    // Second call swallows the duplicate-code error and still succeeds
    initialize_none_account(&pool, 2).await.unwrap();

    let accounts = get_accounts(&pool, 2, false).await.unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].account_code, "NONE");
    assert_eq!(accounts[0].template_code, "NONE");
}

#[tokio::test]
async fn test_get_account_balances_as_of_applies_transaction_signs() {
    let pool = setup_test_db().await;
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    add_test_account(&pool, "CASH", 1000).await;
    add_test_account(&pool, "BANK", 5000).await;

    insert_header(&pool, "INCOME", "NONE", "CASH", "2026-01-05", 300, 0).await;
    insert_header(&pool, "EXPENSE", "CASH", "NONE", "2026-01-06", 100, 0).await;
    insert_header(&pool, "TRANSFER", "BANK", "CASH", "2026-01-07", 2000, 0).await;

    let balances = get_account_balances_as_of(&pool, 2, "2026-01-31")
        .await
        .unwrap();

    let cash = balances.iter().find(|b| b.account_code == "CASH").unwrap();
    let bank = balances.iter().find(|b| b.account_code == "BANK").unwrap();
    assert_eq!(cash.balance, 1000 + 300 - 100 + 2000);
    assert_eq!(bank.balance, 5000 - 2000);
}

#[tokio::test]
async fn test_get_account_balances_as_of_ignores_future_and_scheduled() {
    let pool = setup_test_db().await;
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    add_test_account(&pool, "CASH", 1000).await;

    insert_header(&pool, "INCOME", "NONE", "CASH", "2026-01-05", 300, 0).await;
    // After the as-of date
    insert_header(&pool, "INCOME", "NONE", "CASH", "2026-02-01", 700, 0).await;
    // Not actualised yet
    insert_header(&pool, "INCOME", "NONE", "CASH", "2026-01-06", 900, 1).await;

    let balances = get_account_balances_as_of(&pool, 2, "2026-01-31")
        .await
        .unwrap();

    assert_eq!(balances.len(), 1);
    assert_eq!(balances[0].balance, 1300);
}

/// Fable-5 review #20 — the pre-fix `ACCOUNT_BALANCES_AS_OF` used a
/// first-match CASE that put the TRANSFER-TO arm ahead of the
/// TRANSFER-FROM arm. A self-transfer (from == to == this account)
/// therefore matched only the +TO arm and inflated the account
/// balance by the transfer amount. The write-side guard in
/// `save_transaction_header` rejects new self-transfers, and the
/// query was made symmetric (independent CASE per arm) so any
/// stale row already in the DB nets to zero on the dashboard too.
#[tokio::test]
async fn test_get_account_balances_as_of_self_transfer_nets_to_zero() {
    let pool = setup_test_db().await;
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    add_test_account(&pool, "CASH", 1000).await;

    // Stale self-transfer written before the write-side guard existed.
    insert_header(&pool, "TRANSFER", "CASH", "CASH", "2026-01-05", 2000, 0).await;

    let balances = get_account_balances_as_of(&pool, 2, "2026-01-31")
        .await
        .unwrap();

    let cash = balances.iter().find(|b| b.account_code == "CASH").unwrap();
    assert_eq!(
        cash.balance, 1000,
        "self-transfer must net to zero (pre-fix returned 3000)"
    );
}

#[tokio::test]
async fn test_get_account_balances_as_of_excludes_disabled_accounts_without_balance() {
    let pool = setup_test_db().await;
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    add_test_account(&pool, "CASH", 0).await;
    set_account_disabled(&pool, "CASH", 1).await;

    let balances = get_account_balances_as_of(&pool, 2, "2026-01-31")
        .await
        .unwrap();

    assert!(balances.is_empty());
}

/// Latent-audit M7: a disabled (closed) account that still holds money
/// stays on the dashboard, marked as disabled, so its balance and history
/// do not become unreachable.
#[tokio::test]
async fn test_get_account_balances_as_of_keeps_disabled_accounts_with_balance() {
    let pool = setup_test_db().await;
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    add_test_account(&pool, "CASH", 1000).await;
    set_account_disabled(&pool, "CASH", 1).await;

    let balances = get_account_balances_as_of(&pool, 2, "2026-01-31")
        .await
        .unwrap();

    assert_eq!(balances.len(), 1);
    assert_eq!(balances[0].account_code, "CASH");
    assert_eq!(balances[0].balance, 1000);
    assert_eq!(balances[0].is_disabled, 1);
}

#[tokio::test]
async fn test_initialize_none_account_propagates_failure() {
    // No NONE template exists in the test fixtures, so initialization must
    // fail loudly instead of silently leaving the user without the account.
    let pool = setup_test_db().await;

    let err = initialize_none_account(&pool, 2).await.unwrap_err();
    assert!(err.contains("NONE template"), "unexpected error: {}", err);
    assert!(get_accounts(&pool, 2, false).await.unwrap().is_empty());
}

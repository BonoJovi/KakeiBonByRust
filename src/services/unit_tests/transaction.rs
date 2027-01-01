use super::*;
use sqlx::SqlitePool;
use crate::{consts, sql_queries};

// =========================================================================
// calculate_recommended_total — pure function tests
//
// These cover the contract that the new auto-recalculation flow rests on:
// the per-tax-rate sum is grossed up and rounded *once*, the per-detail
// tax-included classification is honoured, and each rounding mode picks
// the right edge case.
// =========================================================================

fn detail(amount: i64, including: Option<i64>, rate: i64) -> DetailForRecalculation {
    DetailForRecalculation {
        amount,
        amount_including_tax: including,
        tax_rate: rate,
    }
}

#[test]
fn test_calculate_recommended_total_single_pretax_floor() {
    // 1000 yen pre-tax, 8% rate, floor mode → floor(1000 × 1.08) = 1080.
    let details = vec![detail(1000, Some(1080), 8)];
    assert_eq!(
        calculate_recommended_total(&details, consts::TAX_ROUND_DOWN),
        1080
    );
}

#[test]
fn test_calculate_recommended_total_per_rate_sum_avoids_accumulation() {
    // Two 999-yen pre-tax details at 8%: per-detail rounding would give
    // floor(999 × 1.08) × 2 = 2156. Per-rate sum gives floor((999+999) × 1.08)
    // = floor(2157.84) = 2157. The 1-yen difference is exactly the bug
    // this whole refactor exists to fix.
    let details = vec![detail(999, Some(1078), 8), detail(999, Some(1078), 8)];
    assert_eq!(
        calculate_recommended_total(&details, consts::TAX_ROUND_DOWN),
        2157
    );
}

#[test]
fn test_calculate_recommended_total_mixed_tax_rates() {
    // 8% and 10% bucket independently: 1000 × 1.08 + 2000 × 1.10 = 1080 + 2200.
    let details = vec![detail(1000, Some(1080), 8), detail(2000, Some(2200), 10)];
    assert_eq!(
        calculate_recommended_total(&details, consts::TAX_ROUND_DOWN),
        3280
    );
}

#[test]
fn test_calculate_recommended_total_uses_amount_not_amount_including_tax() {
    // AMOUNT is always tax-excluded, so a tax-excluded header grosses up
    // AMOUNT regardless of what AMOUNT_INCLUDING_TAX holds: 200 × 1.08 = 216
    // whether the column is populated, NULL, or equal to AMOUNT.
    for including in [Some(216), None, Some(200)] {
        let details = vec![detail(200, including, 8)];
        assert_eq!(
            calculate_recommended_total(&details, consts::TAX_ROUND_DOWN),
            216,
            "amount_including_tax = {:?}",
            including
        );
    }
}

#[test]
fn test_calculate_recommended_total_tax_rate_zero_passes_through() {
    // tax_rate=0 → no gross-up, even when amount_including_tax happens to
    // disagree (which would be data corruption but should not blow up here).
    let details = vec![detail(500, Some(500), 0), detail(100, None, 0)];
    assert_eq!(
        calculate_recommended_total(&details, consts::TAX_ROUND_DOWN),
        600
    );
}

#[test]
fn test_calculate_recommended_total_half_up_rounding() {
    // 999 × 1.08 = 1078.92 → half-up → 1079.
    let details = vec![detail(999, None, 8)];
    assert_eq!(
        calculate_recommended_total(&details, consts::TAX_ROUND_HALF_UP),
        1079
    );
}

#[test]
fn test_calculate_recommended_total_ceil_rounding() {
    // 999 × 1.08 = 1078.92 → ceil → 1079. Also test exact value: 1000 × 1.08 = 1080
    // (no fractional part) → ceil → 1080.
    let details = vec![detail(999, None, 8)];
    assert_eq!(
        calculate_recommended_total(&details, consts::TAX_ROUND_UP),
        1079
    );
    let exact = vec![detail(1000, None, 8)];
    assert_eq!(
        calculate_recommended_total(&exact, consts::TAX_ROUND_UP),
        1080
    );
}

#[test]
fn test_calculate_recommended_total_with_settings_included_derives_missing_rows() {
    // Tax-included header: each row contributes AMOUNT_INCLUDING_TAX.
    // A row missing it (NULL, or the 0 sentinel on a non-zero AMOUNT)
    // derives it from AMOUNT + TAX_RATE under the header rounding:
    // 1080 (stored) + 1000 × 1.10 = 1100 + 300 × 1.08 = 324 → 2504.
    let details = vec![
        detail(1000, Some(1080), 8),
        detail(1000, None, 10),
        detail(300, Some(0), 8),
    ];
    assert_eq!(
        calculate_recommended_total_with_settings(
            &details,
            consts::TAX_ROUND_DOWN,
            consts::TAX_INCLUDED
        ),
        2504
    );
}

#[test]
fn test_calculate_recommended_total_empty_returns_zero() {
    let details: Vec<DetailForRecalculation> = vec![];
    assert_eq!(
        calculate_recommended_total(&details, consts::TAX_ROUND_DOWN),
        0
    );
}

// find_matching_pattern — bulk-recalculation classifier tests
// ============================================================
// These pin the preferred-first behaviour that closes
// Fable-5 review #2 (bulk recalculation silently downgrading the user's
// chosen rounding mode to FLOOR on receipts with no fractional
// remainder).

/// Fable-5 review #2 — 500円 × 10% = 550円 exactly. With
/// `(HALF_UP, EXCLUDED)` stored on the header, the pre-fix
/// classifier tried PATTERNS in fixed order starting from
/// `(FLOOR, EXCLUDED)` — which also produces 550 — and returned
/// FLOOR, so the bulk recalculation downgraded the user's chosen
/// rounding mode. The preferred-first check now returns the
/// stored setting verbatim whenever it reproduces the total.
#[test]
fn test_find_matching_pattern_preserves_user_half_up_when_settings_match() {
    let details = vec![DetailForRecalculation {
        amount: 500,
        amount_including_tax: Some(0),
        tax_rate: 10,
    }];
    let preferred = (consts::TAX_ROUND_HALF_UP, consts::TAX_EXCLUDED);
    assert_eq!(
        find_matching_pattern(&details, 550, preferred),
        Some(preferred),
        "HALF_UP + EXCLUDED must be preserved when it reproduces the total"
    );
}

/// Companion pin — `(UP, EXCLUDED)` on a round-cent receipt used
/// to be downgraded to FLOOR for the same reason.
#[test]
fn test_find_matching_pattern_preserves_user_ceil_when_settings_match() {
    let details = vec![DetailForRecalculation {
        amount: 500,
        amount_including_tax: Some(0),
        tax_rate: 10,
    }];
    let preferred = (consts::TAX_ROUND_UP, consts::TAX_EXCLUDED);
    assert_eq!(
        find_matching_pattern(&details, 550, preferred),
        Some(preferred),
    );
}

/// When the preferred pair does not reproduce the total, the
/// classifier must fall back to the priority-ordered PATTERNS
/// list — the same behaviour the old code had for every input.
#[test]
fn test_find_matching_pattern_falls_back_to_priority_when_preferred_mismatches() {
    // 333円 × 2 @8%: tax-included sums the per-row prices 359 + 359 = 718,
    // while tax-excluded grosses up 666 × 1.08 = 719.28 → FLOOR/HALF_UP 719,
    // CEIL 720. Target 719 with the header stored as HALF_UP + INCLUDED
    // (→ 718) misses the preferred check, and the priority-ordered
    // fallback lands on FLOOR + EXCLUDED first.
    let details = vec![
        DetailForRecalculation {
            amount: 333,
            amount_including_tax: Some(359),
            tax_rate: 8,
        };
        2
    ];
    let preferred = (consts::TAX_ROUND_HALF_UP, consts::TAX_INCLUDED);
    assert_eq!(
        find_matching_pattern(&details, 719, preferred),
        Some((consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED)),
        "fallback must pick the first PATTERNS entry that fits"
    );
}

/// Sanity: when no pattern — preferred or fallback — reproduces
/// the target, the classifier returns `None` and the caller
/// overwrites TOTAL_AMOUNT instead of the setting columns.
#[test]
fn test_find_matching_pattern_returns_none_when_no_pattern_fits() {
    let details = vec![DetailForRecalculation {
        amount: 100,
        amount_including_tax: Some(0),
        tax_rate: 10,
    }];
    // No settings combination produces 999 from 100@10%.
    let preferred = (consts::TAX_ROUND_HALF_UP, consts::TAX_EXCLUDED);
    assert_eq!(find_matching_pattern(&details, 999, preferred), None);
}

async fn setup_test_db() -> SqlitePool {
    // Create in-memory database
    let pool = SqlitePool::connect(":memory:")
        .await
        .expect("Failed to create test database");

    // Create USERS table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_USERS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Insert test user
    sqlx::query(sql_queries::TEST_TRANSACTION_INSERT_USER)
        .execute(&pool)
        .await
        .unwrap();

    // Create MEMOS table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_MEMOS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Create CATEGORY1 table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_CATEGORY1_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Insert test category
    sqlx::query(sql_queries::TEST_TRANSACTION_INSERT_CATEGORY1)
        .execute(&pool)
        .await
        .unwrap();

    // Create ACCOUNTS table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_ACCOUNTS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Insert test accounts
    sqlx::query(sql_queries::TEST_TRANSACTION_INSERT_ACCOUNT_CASH)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(sql_queries::TEST_TRANSACTION_INSERT_ACCOUNT_BANK)
        .execute(&pool)
        .await
        .unwrap();

    // Create TRANSACTIONS_HEADER table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_HEADER_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_CANCELLATIONS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Create SHOPS table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_SHOPS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Create CATEGORY2 table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_CATEGORY2_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Insert test category2
    sqlx::query(sql_queries::TEST_TRANSACTION_INSERT_CATEGORY2)
        .execute(&pool)
        .await
        .unwrap();

    // Create CATEGORY3 table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_CATEGORY3_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Insert test category3
    sqlx::query(sql_queries::TEST_TRANSACTION_INSERT_CATEGORY3)
        .execute(&pool)
        .await
        .unwrap();

    // Category name tables joined by the list / detail queries
    for statement in [
        sql_queries::TEST_TRANSACTION_CREATE_CATEGORY1_I18N_TABLE,
        sql_queries::TEST_TRANSACTION_CREATE_CATEGORY2_I18N_TABLE,
        sql_queries::TEST_TRANSACTION_CREATE_CATEGORY3_I18N_TABLE,
    ] {
        sqlx::query(statement).execute(&pool).await.unwrap();
    }

    // Create MANUFACTURERS and PRODUCTS tables (v2.6.0: needed for the
    // LEFT JOIN in TRANSACTION_DETAIL_GET_WITH_INFO; tests don't populate
    // master rows by default, so the JOIN just yields NULLs for the
    // free-text path that most tests exercise).
    sqlx::query(sql_queries::TEST_MANUFACTURER_CREATE_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(sql_queries::TEST_PRODUCT_CREATE_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Create TRANSACTIONS_DETAIL table
    sqlx::query(sql_queries::TEST_TRANSACTION_CREATE_DETAIL_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    // Recurring rule tables. MEMO_COUNT_USAGE queries these to detect
    // memos shared with recurring rules; without them, every UPDATE /
    // DELETE path that touches a memo would fail with "no such table"
    // even when the test itself does not exercise recurring rules.
    sqlx::query(sql_queries::CREATE_RECURRING_RULES_TABLE)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(sql_queries::CREATE_RECURRING_RULE_DETAILS_TABLE)
        .execute(&pool)
        .await
        .unwrap();

    pool
}

/// Same in-memory schema as `setup_test_db`, plus `PRAGMA foreign_keys
/// = ON` so tests can exercise production-equivalent FK enforcement
/// (needed for regression tests around MEMO_DELETE ordering, since the
/// bug only surfaces when the MEMOS FK is actually enforced).
async fn setup_test_db_with_foreign_keys() -> SqlitePool {
    let pool = setup_test_db().await;
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await
        .unwrap();
    pool
}

/// Helper: create a transaction header and return its ID
async fn create_test_header(service: &TransactionService) -> i64 {
    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 10000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    service.save_transaction_header(2, request).await.unwrap()
}

/// Helper: create a basic detail request
fn basic_detail_request() -> SaveTransactionDetailRequest {
    SaveTransactionDetailRequest {
        detail_id: None,
        category1_code: "EXPENSE".to_string(),
        category2_code: Some("FOOD".to_string()),
        category3_code: Some("GROCERY".to_string()),
        item_name: "Rice".to_string(),
        amount: 500,
        tax_rate: 8,
        tax_amount: 40,
        amount_including_tax: Some(540),
        product_id: None,
        memo: None,
    }
}

#[tokio::test]
async fn test_save_transaction_header_with_tax_excluded() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 10000,
        tax_rounding_type: consts::TAX_ROUND_HALF_UP,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some("Test transaction".to_string()),
        is_scheduled: None,
    };

    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_ok());
    
    let transaction_id = result.unwrap();
    assert!(transaction_id > 0);

    // Verify the transaction was saved with correct tax_included_type
    let header_result = service.get_transaction_header_with_info(2, transaction_id).await;
    assert!(header_result.is_ok());
    
    let header = header_result.unwrap();
    assert_eq!(header.tax_included_type, consts::TAX_EXCLUDED);
    assert_eq!(header.total_amount, 10000);
}

#[tokio::test]
async fn test_save_transaction_header_with_tax_included() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 10800,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_INCLUDED,
        memo: Some("Tax included transaction".to_string()),
        is_scheduled: None,
    };

    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_ok());
    
    let transaction_id = result.unwrap();
    
    // Verify the transaction was saved with correct tax_included_type
    let header_result = service.get_transaction_header_with_info(2, transaction_id).await;
    assert!(header_result.is_ok());
    
    let header = header_result.unwrap();
    assert_eq!(header.tax_included_type, consts::TAX_INCLUDED);
    assert_eq!(header.total_amount, 10800);
}

#[tokio::test]
async fn test_update_transaction_header_tax_type() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    // Create initial transaction with tax excluded
    let initial_request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 10000,
        tax_rounding_type: consts::TAX_ROUND_HALF_UP,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };

    let transaction_id = service.save_transaction_header(2, initial_request).await.unwrap();

    // Update to tax included
    let update_request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 10800,
        tax_rounding_type: consts::TAX_ROUND_HALF_UP,
        tax_included_type: consts::TAX_INCLUDED,
        memo: None,
        is_scheduled: None,
    };

    let update_result = service.update_transaction_header(2, transaction_id, update_request).await;
    assert!(update_result.is_ok());

    // Verify the update
    let header = service.get_transaction_header_with_info(2, transaction_id).await.unwrap();
    assert_eq!(header.tax_included_type, consts::TAX_INCLUDED);
    assert_eq!(header.total_amount, 10800);
}

#[tokio::test]
async fn test_default_tax_type_is_excluded() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    // Create transaction using default tax type (should be TAX_EXCLUDED = 1)
    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 10000,
        tax_rounding_type: consts::TAX_ROUND_HALF_UP,
        tax_included_type: consts::TAX_EXCLUDED, // Explicitly set default
        memo: None,
        is_scheduled: None,
    };

    let transaction_id = service.save_transaction_header(2, request).await.unwrap();
    let header = service.get_transaction_header_with_info(2, transaction_id).await.unwrap();
    
    assert_eq!(header.tax_included_type, consts::TAX_EXCLUDED);
}

#[tokio::test]
async fn test_tax_type_validation_values() {
    // Test that our constants match expected values
    assert_eq!(consts::TAX_INCLUDED, 0, "TAX_INCLUDED should be 0");
    assert_eq!(consts::TAX_EXCLUDED, 1, "TAX_EXCLUDED should be 1");
}

// ========================================================================
// Transaction Detail Tests
// ========================================================================

#[tokio::test]
async fn test_add_transaction_detail() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = basic_detail_request();
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_ok(), "add_transaction_detail failed: {:?}", result.err());

    let detail_id = result.unwrap();
    assert!(detail_id > 0);
}

#[tokio::test]
async fn test_add_transaction_detail_with_amount_including_tax() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        detail_id: None,
        category1_code: "EXPENSE".to_string(),
        category2_code: Some("FOOD".to_string()),
        category3_code: Some("GROCERY".to_string()),
        item_name: "Bread".to_string(),
        amount: 200,
        tax_rate: 8,
        tax_amount: 16,
        amount_including_tax: Some(216),
        product_id: None,
        memo: Some("Test memo".to_string()),
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Verify via get_transaction_details
    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].detail_id, detail_id);
    assert_eq!(details[0].item_name, "Bread");
    assert_eq!(details[0].amount, 200);
    assert_eq!(details[0].tax_amount, 16);
    assert_eq!(details[0].tax_rate, 8);
    assert_eq!(details[0].amount_including_tax, Some(216));
    assert_eq!(details[0].memo_text, Some("Test memo".to_string()));
}

#[tokio::test]
async fn test_add_transaction_detail_without_amount_including_tax() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        detail_id: None,
        category1_code: "EXPENSE".to_string(),
        category2_code: Some("FOOD".to_string()),
        category3_code: Some("GROCERY".to_string()),
        item_name: "Water".to_string(),
        amount: 100,
        tax_rate: 0,
        tax_amount: 0,
        amount_including_tax: None,
        product_id: None,
        memo: None,
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].detail_id, detail_id);
    assert_eq!(details[0].amount_including_tax, None);
    assert_eq!(details[0].memo_text, None);
}

#[tokio::test]
async fn test_add_multiple_details() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request1 = SaveTransactionDetailRequest {
        item_name: "Item A".to_string(),
        amount: 100,
        ..basic_detail_request()
    };
    let request2 = SaveTransactionDetailRequest {
        item_name: "Item B".to_string(),
        amount: 200,
        ..basic_detail_request()
    };

    service.add_transaction_detail(2, transaction_id, request1).await.unwrap();
    service.add_transaction_detail(2, transaction_id, request2).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 2);
    assert_eq!(details[0].item_name, "Item A");
    assert_eq!(details[1].item_name, "Item B");
}

#[tokio::test]
async fn test_update_transaction_detail() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = basic_detail_request();
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Update the detail
    let update_request = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        category1_code: "EXPENSE".to_string(),
        category2_code: Some("FOOD".to_string()),
        category3_code: Some("GROCERY".to_string()),
        item_name: "Updated Rice".to_string(),
        amount: 600,
        tax_rate: 10,
        tax_amount: 60,
        amount_including_tax: Some(660),
        product_id: None,
        memo: Some("Updated memo".to_string()),
    };
    let result = service.update_transaction_detail(2, detail_id, update_request).await;
    assert!(result.is_ok(), "update_transaction_detail failed: {:?}", result.err());

    // Verify updated values
    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].item_name, "Updated Rice");
    assert_eq!(details[0].amount, 600);
    assert_eq!(details[0].tax_rate, 10);
    assert_eq!(details[0].tax_amount, 60);
    assert_eq!(details[0].amount_including_tax, Some(660));
    assert_eq!(details[0].memo_text, Some("Updated memo".to_string()));
}

#[tokio::test]
async fn test_delete_transaction_detail() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = basic_detail_request();
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Verify it exists
    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);

    // Delete
    let result = service.delete_transaction_detail(2, detail_id).await;
    assert!(result.is_ok(), "delete_transaction_detail failed: {:?}", result.err());

    // Verify it's gone
    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 0);
}

#[tokio::test]
async fn test_delete_transaction_detail_with_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        memo: Some("Memo to delete".to_string()),
        ..basic_detail_request()
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Delete (should also delete the memo)
    service.delete_transaction_detail(2, detail_id).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 0);
}

#[tokio::test]
async fn test_delete_nonexistent_detail() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let result = service.delete_transaction_detail(2, 99999).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_update_nonexistent_detail() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = basic_detail_request();
    let result = service.update_transaction_detail(2, 99999, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_detail_validation_empty_item_name() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        item_name: "".to_string(),
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_detail_validation_negative_amount() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        amount: -1,
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_detail_validation_invalid_tax_rate() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        tax_rate: 101,
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_detail_validation_negative_tax_amount() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        tax_amount: -1,
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_detail_validation_item_name_too_long() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        item_name: "A".repeat(201),
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_detail_validation_memo_too_long() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        memo: Some("A".repeat(1001)),
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_get_details_empty_transaction() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 0);
}

#[tokio::test]
async fn test_detail_user_isolation() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = basic_detail_request();
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Different user (user_id=999) should not see the detail
    let details = service.get_transaction_details(999, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 0);

    // Different user should not be able to update
    let update_request = basic_detail_request();
    let result = service.update_transaction_detail(999, detail_id, update_request).await;
    assert!(result.is_err());

    // Different user should not be able to delete
    let result = service.delete_transaction_detail(999, detail_id).await;
    assert!(result.is_err());
}

// ========================================================================
// Transaction Detail - Boundary Value Tests
// ========================================================================

#[tokio::test]
async fn test_detail_amount_zero() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        amount: 0,
        tax_amount: 0,
        amount_including_tax: Some(0),
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_ok(), "amount=0 should be valid");
}

#[tokio::test]
async fn test_detail_amount_max() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        amount: 999_999_999,
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_ok(), "amount=999_999_999 should be valid");
}

#[tokio::test]
async fn test_detail_amount_over_max() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        amount: 1_000_000_000,
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err(), "amount=1_000_000_000 should be invalid");
}

#[tokio::test]
async fn test_detail_tax_rate_negative() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        tax_rate: -1,
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err(), "tax_rate=-1 should be invalid");
}

#[tokio::test]
async fn test_detail_tax_rate_boundary_values() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // tax_rate=0 should be valid
    let request = SaveTransactionDetailRequest {
        tax_rate: 0,
        ..basic_detail_request()
    };
    assert!(service.add_transaction_detail(2, transaction_id, request).await.is_ok());

    // tax_rate=100 should be valid
    let request = SaveTransactionDetailRequest {
        tax_rate: 100,
        ..basic_detail_request()
    };
    assert!(service.add_transaction_detail(2, transaction_id, request).await.is_ok());
}

#[tokio::test]
async fn test_add_detail_without_category2_category3() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        detail_id: None,
        category1_code: "EXPENSE".to_string(),
        category2_code: None,
        category3_code: None,
        item_name: "Miscellaneous".to_string(),
        amount: 300,
        tax_rate: 0,
        tax_amount: 0,
        amount_including_tax: None,
        product_id: None,
        memo: None,
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].detail_id, detail_id);
    assert_eq!(details[0].category1_code, "EXPENSE");
    assert_eq!(details[0].category2_code, None);
    assert_eq!(details[0].category3_code, None);
    assert_eq!(details[0].item_name, "Miscellaneous");
    assert_eq!(details[0].amount, 300);
}

#[tokio::test]
async fn test_add_detail_with_category2_only() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        detail_id: None,
        category1_code: "EXPENSE".to_string(),
        category2_code: Some("FOOD".to_string()),
        category3_code: None,
        item_name: "Lunch".to_string(),
        amount: 800,
        tax_rate: 10,
        tax_amount: 80,
        amount_including_tax: Some(880),
        product_id: None,
        memo: None,
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].detail_id, detail_id);
    assert_eq!(details[0].category2_code, Some("FOOD".to_string()));
    assert_eq!(details[0].category3_code, None);
}

#[tokio::test]
async fn test_detail_item_name_whitespace_only() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        item_name: "   ".to_string(),
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_err(), "whitespace-only item_name should be invalid");
}

#[tokio::test]
async fn test_detail_item_name_exactly_200_chars() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        item_name: "A".repeat(200),
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_ok(), "item_name of exactly 200 chars should be valid");
}

#[tokio::test]
async fn test_detail_memo_empty_string() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        memo: Some("".to_string()),
        ..basic_detail_request()
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].detail_id, detail_id);
    assert_eq!(details[0].memo_text, None, "empty string memo should result in no memo");
}

#[tokio::test]
async fn test_detail_memo_exactly_1000_chars() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionDetailRequest {
        memo: Some("A".repeat(1000)),
        ..basic_detail_request()
    };
    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_ok(), "memo of exactly 1000 chars should be valid");
}

// ========================================================================
// Transaction Detail - Update Memo Patterns
// ========================================================================

#[tokio::test]
async fn test_update_detail_add_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // Create detail without memo
    let request = basic_detail_request();
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Update to add memo
    let update = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        memo: Some("New memo".to_string()),
        ..basic_detail_request()
    };
    service.update_transaction_detail(2, detail_id, update).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details[0].memo_text, Some("New memo".to_string()));
}

#[tokio::test]
async fn test_update_detail_change_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // Create detail with memo
    let request = SaveTransactionDetailRequest {
        memo: Some("Original".to_string()),
        ..basic_detail_request()
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Update memo text
    let update = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        memo: Some("Changed".to_string()),
        ..basic_detail_request()
    };
    service.update_transaction_detail(2, detail_id, update).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details[0].memo_text, Some("Changed".to_string()));
}

#[tokio::test]
async fn test_update_detail_remove_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // Create detail with memo
    let request = SaveTransactionDetailRequest {
        memo: Some("To be removed".to_string()),
        ..basic_detail_request()
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Update with empty memo to remove
    let update = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        memo: Some("".to_string()),
        ..basic_detail_request()
    };
    service.update_transaction_detail(2, detail_id, update).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details[0].memo_text, None);
}

#[tokio::test]
async fn test_update_detail_keep_memo_with_none() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // Create detail with memo
    let request = SaveTransactionDetailRequest {
        memo: Some("Keep this".to_string()),
        ..basic_detail_request()
    };
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    // Update with memo=None (should keep existing memo)
    let update = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        item_name: "Updated name".to_string(),
        memo: None,
        ..basic_detail_request()
    };
    service.update_transaction_detail(2, detail_id, update).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details[0].item_name, "Updated name");
    assert_eq!(details[0].memo_text, Some("Keep this".to_string()));
}

#[tokio::test]
async fn test_update_detail_validation_empty_item_name() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = basic_detail_request();
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let update = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        item_name: "".to_string(),
        ..basic_detail_request()
    };
    let result = service.update_transaction_detail(2, detail_id, update).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_update_detail_validation_negative_amount() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = basic_detail_request();
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let update = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        amount: -1,
        ..basic_detail_request()
    };
    let result = service.update_transaction_detail(2, detail_id, update).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_update_detail_validation_memo_too_long() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = basic_detail_request();
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let update = SaveTransactionDetailRequest {
        detail_id: Some(detail_id),
        memo: Some("A".repeat(1001)),
        ..basic_detail_request()
    };
    let result = service.update_transaction_detail(2, detail_id, update).await;
    assert!(result.is_err());
}

// ========================================================================
// Transaction Header - Validation Tests (previously missing)
// ========================================================================

#[tokio::test]
async fn test_save_header_invalid_date_format() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01".to_string(), // Missing time part
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_err(), "short date format should be rejected");
}

#[tokio::test]
async fn test_save_header_negative_amount() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: -1,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_save_header_amount_over_max() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1_000_000_000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_save_header_amount_zero() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 0,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_ok(), "amount=0 should be valid");
}

#[tokio::test]
async fn test_save_header_invalid_tax_rounding_type() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: 99,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_err(), "invalid tax_rounding_type should be rejected");
}

#[tokio::test]
async fn test_save_header_memo_too_long() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some("A".repeat(1001)),
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_save_header_empty_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some("".to_string()),
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(result.is_ok(), "empty memo should be treated as no memo");
}

#[tokio::test]
async fn test_save_header_with_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 5000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some("Header memo".to_string()),
        is_scheduled: None,
    };
    let transaction_id = service.save_transaction_header(2, request).await.unwrap();

    let (header, memo_text) = service.get_transaction_header_with_memo(2, transaction_id).await.unwrap();
    assert!(header.memo_id.is_some());
    assert_eq!(memo_text, Some("Header memo".to_string()));
}

#[tokio::test]
async fn test_save_header_all_tax_rounding_types() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    for rounding_type in [consts::TAX_ROUND_DOWN, consts::TAX_ROUND_HALF_UP, consts::TAX_ROUND_UP] {
        let request = SaveTransactionRequest {
            shop_id: None,
            category1_code: "EXPENSE".to_string(),
            from_account_code: "CASH".to_string(),
            to_account_code: "BANK".to_string(),
            transaction_date: "2024-01-01 10:00:00".to_string(),
            total_amount: 1000,
            tax_rounding_type: rounding_type,
            tax_included_type: consts::TAX_EXCLUDED,
            memo: None,
            is_scheduled: None,
        };
        let result = service.save_transaction_header(2, request).await;
        assert!(result.is_ok(), "tax_rounding_type={} should be valid", rounding_type);
    }
}

#[tokio::test]
async fn test_update_header_nonexistent() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.update_transaction_header(2, 99999, request).await;
    assert!(result.is_err(), "updating nonexistent header should fail");
}

#[tokio::test]
async fn test_update_header_invalid_date() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "bad-date".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.update_transaction_header(2, transaction_id, request).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_update_header_invalid_tax_rounding() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: 5,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.update_transaction_header(2, transaction_id, request).await;
    assert!(result.is_err());
}

/// CodeRabbit review on #125 — before the fix, `save_transaction_header`
/// only validated `tax_rounding_type` and let an unknown
/// `tax_included_type` (e.g. 99) reach the DB. `find_matching_pattern`
/// would then take the bogus value as `preferred` and, with the
/// preferred-first check, silently keep it across bulk recalculation.
/// Guard added at the service entry point rejects the write outright.
#[tokio::test]
async fn test_save_header_rejects_invalid_tax_included_type() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: 99,
        memo: None,
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(
        matches!(result, Err(TransactionError::ValidationError(_))),
        "unknown tax_included_type must be rejected, got {:?}",
        result
    );
}

/// Companion pin for `update_transaction_header` — same
/// class-of-defect blocked at the update entry point.
#[tokio::test]
async fn test_update_header_rejects_invalid_tax_included_type() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: 42,
        memo: None,
        is_scheduled: None,
    };
    let result = service.update_transaction_header(2, transaction_id, request).await;
    assert!(
        matches!(result, Err(TransactionError::ValidationError(_))),
        "unknown tax_included_type must be rejected on update, got {:?}",
        result
    );
}

/// Fable-5 review #20 — TRANSFER with the same source and
/// destination account nets to zero but historically inflated the
/// dashboard balance because `ACCOUNT_BALANCES_AS_OF` counted the
/// +TO arm first and stopped. The write-side guard now rejects
/// this outright at both entry points.
#[tokio::test]
async fn test_save_header_rejects_transfer_from_equals_to() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "TRANSFER".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "CASH".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 2000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(
        matches!(result, Err(TransactionError::TransferSameAccount)),
        "TRANSFER with from == to must be rejected with the typed variant, got {:?}",
        result
    );
}

/// Companion pin for `update_transaction_header` — same guard on
/// the edit path so a valid TRANSFER cannot be mutated into a
/// self-transfer.
#[tokio::test]
async fn test_update_header_rejects_transfer_from_equals_to() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "TRANSFER".to_string(),
        from_account_code: "BANK".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 3000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let result = service.update_transaction_header(2, transaction_id, request).await;
    assert!(
        matches!(result, Err(TransactionError::TransferSameAccount)),
        "TRANSFER with from == to must be rejected on update with the typed variant, got {:?}",
        result
    );
}

/// A header whose category needs an account (EXPENSE: FROM, INCOME: TO,
/// TRANSFER: both) was saved with that side left as the NONE account.
/// The dashboard hides NONE, so the amount was counted as an expense or
/// income but moved no account balance.
fn account_request(category1: &str, from: &str, to: &str) -> SaveTransactionRequest {
    SaveTransactionRequest {
        shop_id: None,
        category1_code: category1.to_string(),
        from_account_code: from.to_string(),
        to_account_code: to.to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    }
}

#[tokio::test]
async fn test_save_header_rejects_missing_account_when_category_needs_it() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    for (category1, from, to) in [
        ("EXPENSE", "NONE", "NONE"),
        ("INCOME", "NONE", "NONE"),
        ("TRANSFER", "NONE", "BANK"),
        ("TRANSFER", "CASH", "NONE"),
    ] {
        let result = service
            .save_transaction_header(2, account_request(category1, from, to))
            .await;
        let code = result.err().map(|e| ApiError::from(e).code);
        assert_eq!(
            code.as_deref(),
            Some("account_required"),
            "{} with FROM={} TO={} must be refused with account_required",
            category1, from, to
        );
    }
}

#[tokio::test]
async fn test_update_header_rejects_missing_account_when_category_needs_it() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    for (category1, from, to) in [
        ("EXPENSE", "NONE", "BANK"),
        ("INCOME", "CASH", "NONE"),
        ("TRANSFER", "NONE", "BANK"),
    ] {
        let result = service
            .update_transaction_header(2, transaction_id, account_request(category1, from, to))
            .await;
        let code = result.err().map(|e| ApiError::from(e).code);
        assert_eq!(
            code.as_deref(),
            Some("account_required"),
            "{} with FROM={} TO={} must be refused on update with account_required",
            category1, from, to
        );
    }
}

#[tokio::test]
async fn test_update_header_accepts_income_when_only_to_account_is_given() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // Only the TO side is required for an income; FROM stays NONE.
    let result = service
        .update_transaction_header(2, transaction_id, account_request("INCOME", "NONE", "BANK"))
        .await;
    assert!(result.is_ok(), "an income with a TO account must be saved, got {:?}", result);
}

/// Fable-5 review #6 — `save_transaction_header` used to run the
/// MEMO insert and the TRANSACTION_HEADER insert on separate pool
/// connections. If the HEADER insert tripped an FK, the MEMO row
/// had already committed and stayed behind forever. This pin
/// drives a real FK failure on the HEADER insert via a composite
/// `(USER_ID, CATEGORY1_CODE) → CATEGORY1` violation (same trick
/// the #7 rollback pin uses) and asserts the MEMOS row for
/// "leak-me-6" is not left behind. Uses
/// `setup_test_db_with_foreign_keys` so PRAGMA foreign_keys is on.
#[tokio::test]
async fn test_save_header_failure_rolls_back_memo_insert_in_same_tx() {
    let pool = setup_test_db_with_foreign_keys().await;

    // Install a local trigger that fails the HEADER insert for a
    // sentinel `CATEGORY1_CODE`. We can't use the FK trick from
    // the #7 detail pin because `TEST_TRANSACTION_CREATE_HEADER_TABLE`
    // is a minimal shape shared across four modules (account /
    // product / shop / transaction) and doesn't declare the
    // production `(USER_ID, CATEGORY1_CODE) → CATEGORY1` FK.
    // A `RAISE(FAIL)` inside a BEFORE INSERT trigger fires
    // deterministically inside whatever transaction the caller
    // opened, so a rollback pin for `save_transaction_header`
    // becomes a one-line schema addition — no cross-module drag.
    sqlx::query(crate::sql_queries::TEST_SAVE_HEADER_INSTALL_ROLLBACK_TRIGGER)
        .execute(&pool)
        .await
        .unwrap();

    let service = TransactionService::new(pool.clone());

    let request = SaveTransactionRequest {
        shop_id: None,
        // Trips the trigger inside the tx AFTER the MEMO row
        // has been written but BEFORE tx.commit(). Pre-fix, the
        // MEMO insert had already committed on its own
        // connection, so the "leak-me-6" body was orphaned even
        // when the HEADER failed. Post-fix, both writes share
        // one tx and the trigger's RAISE(FAIL) rolls the MEMO
        // insert back too.
        category1_code: "DOES_NOT_EXIST".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 5000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some("leak-me-6".to_string()),
        is_scheduled: None,
    };
    let result = service.save_transaction_header(2, request).await;
    assert!(
        result.is_err(),
        "HEADER insert must fail on the trigger's RAISE(FAIL), got: {:?}",
        result,
    );

    let leaked: i64 = sqlx::query_scalar(sql_queries::TEST_ADD_DETAIL_COUNT_MEMOS_ORPHAN)
        .bind("leak-me-6")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        leaked, 0,
        "MEMO insert must roll back with the failed HEADER insert — no orphan row",
    );
}

/// Fable-5 review #6 companion — reusing
/// `get_or_create_memo_id_in_tx` in `save_transaction_header`
/// also dedups the memo body across saves, matching what
/// `add_transaction_detail` already does after Fable-5 #7. Two
/// headers with the same typed memo should end up on one MEMOS
/// row and share MEMO_ID.
#[tokio::test]
async fn test_save_header_dedupes_memo_text_across_multiple_saves() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());

    let make_request = || SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some("shared header memo".to_string()),
        is_scheduled: None,
    };

    let first_transaction_id = service.save_transaction_header(2, make_request()).await.unwrap();
    let second_transaction_id = service.save_transaction_header(2, make_request()).await.unwrap();

    // Both headers must reference the SAME MEMO_ID.
    let memo_ids: Vec<i64> = sqlx::query_scalar(
        crate::sql_queries::TEST_SAVE_HEADER_SELECT_MEMO_IDS_BY_TRANSACTION_PAIR,
    )
    .bind(first_transaction_id)
    .bind(second_transaction_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(memo_ids.len(), 2, "both headers must carry a MEMO_ID");
    assert_eq!(
        memo_ids[0], memo_ids[1],
        "second save must reuse the first save's MEMO_ID (Fable-5 #6 dedup)",
    );

    // Exactly one MEMOS row exists for that text — no duplicate.
    let memo_row_count: i64 = sqlx::query_scalar(sql_queries::TEST_ADD_DETAIL_COUNT_MEMOS_BY_TEXT)
        .bind(2i64)
        .bind("shared header memo")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(memo_row_count, 1);
}

// ========================================================================
// IS_SCHEDULED Tests
// ========================================================================

#[tokio::test]
async fn test_save_scheduled_transaction() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-02-01 10:00:00".to_string(),
        total_amount: 5000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: Some(1),
    };
    let transaction_id = service.save_transaction_header(2, request).await.unwrap();

    let header = service.get_transaction_header(2, transaction_id).await.unwrap();
    assert_eq!(header.is_scheduled, 1);
}

#[tokio::test]
async fn test_save_default_not_scheduled() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-02-01 10:00:00".to_string(),
        total_amount: 5000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let transaction_id = service.save_transaction_header(2, request).await.unwrap();

    let header = service.get_transaction_header(2, transaction_id).await.unwrap();
    assert_eq!(header.is_scheduled, 0);
}

#[tokio::test]
async fn test_confirm_scheduled_transaction() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    // Create a scheduled transaction
    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-02-01 10:00:00".to_string(),
        total_amount: 5000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: Some(1),
    };
    let transaction_id = service.save_transaction_header(2, request).await.unwrap();

    // Confirm it
    service.confirm_scheduled_transaction(2, transaction_id).await.unwrap();

    // Verify it's now actual
    let header = service.get_transaction_header(2, transaction_id).await.unwrap();
    assert_eq!(header.is_scheduled, 0);
}

/// A scheduled header saved before the account check (#238) can lack the
/// account its category needs. Confirming it must not turn it into an
/// actual transaction that moves no account balance; the user is asked
/// to choose the account first (`account_required`).
#[tokio::test]
async fn test_confirm_scheduled_rejects_missing_account_when_category_needs_it() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());

    let request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "NONE".to_string(),
        transaction_date: "2024-02-01 10:00:00".to_string(),
        total_amount: 5000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: Some(1),
    };
    let transaction_id = service.save_transaction_header(2, request).await.unwrap();
    sqlx::query(sql_queries::TEST_TRANSACTION_HEADER_SET_ACCOUNTS)
        .bind("NONE")
        .bind("NONE")
        .bind(transaction_id)
        .execute(&pool)
        .await
        .unwrap();

    let result = service.confirm_scheduled_transaction(2, transaction_id).await;
    let code = result.err().map(|e| ApiError::from(e).code);
    assert_eq!(code.as_deref(), Some("account_required"));

    let header = service.get_transaction_header(2, transaction_id).await.unwrap();
    assert_eq!(header.is_scheduled, 1, "the refused header must stay scheduled");
}

#[tokio::test]
async fn test_confirm_already_actual_transaction_fails() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    // Create a normal (actual) transaction
    let transaction_id = create_test_header(&service).await;

    // Trying to confirm should fail (it's already actual, IS_SCHEDULED = 0)
    let result = service.confirm_scheduled_transaction(2, transaction_id).await;
    assert!(result.is_err());
}

/// Regression test: filtering by category2_code/category3_code used to be
/// silently ignored (the placeholder discarded the value via `let _ = ...`).
/// As a result the list page returned every row of the parent category1.
#[tokio::test]
async fn test_get_transactions_filters_by_category2_and_category3() {
    let pool = setup_test_db().await;

    // Add a second CATEGORY2/CATEGORY3 so we can split detail rows across them.
    sqlx::query(
        "INSERT INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER, CATEGORY2_NAME) \
             VALUES (2, 'EXPENSE', 'OTHER', 2, 'その他')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO CATEGORY3 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, DISPLAY_ORDER, CATEGORY3_NAME) \
             VALUES (2, 'EXPENSE', 'OTHER', 'MISC', 1, 'その他雑費')",
    )
    .execute(&pool)
    .await
    .unwrap();

    let service = TransactionService::new(pool);

    // Header A: a single FOOD/GROCERY detail line.
    let header_a = create_test_header(&service).await;
    service
        .add_transaction_detail(2, header_a, basic_detail_request())
        .await
        .unwrap();

    // Header B: a single OTHER/MISC detail line (same CATEGORY1 = EXPENSE).
    let header_b = create_test_header(&service).await;
    service
        .add_transaction_detail(
            2,
            header_b,
            SaveTransactionDetailRequest {
                detail_id: None,
                category1_code: "EXPENSE".to_string(),
                category2_code: Some("OTHER".to_string()),
                category3_code: Some("MISC".to_string()),
                item_name: "Misc".to_string(),
                amount: 200,
                tax_rate: 8,
                tax_amount: 16,
                amount_including_tax: Some(216),
                product_id: None,
                memo: None,
            },
        )
        .await
        .unwrap();

    // No filter: both transactions returned.
    let all = service
        .get_transactions(2, None, None, None, None, None, None, None, None, false, 1, 50, "ja")
        .await
        .unwrap();
    assert_eq!(all.total_count, 2);

    // CATEGORY2 = FOOD: only header A.
    let food = service
        .get_transactions(2, None, None, Some("EXPENSE"), Some("FOOD"), None, None, None, None, false, 1, 50, "ja")
        .await
        .unwrap();
    assert_eq!(food.total_count, 1);
    assert_eq!(food.transactions[0].transaction_id, header_a);

    // CATEGORY2 = OTHER: only header B.
    let other = service
        .get_transactions(2, None, None, Some("EXPENSE"), Some("OTHER"), None, None, None, None, false, 1, 50, "ja")
        .await
        .unwrap();
    assert_eq!(other.total_count, 1);
    assert_eq!(other.transactions[0].transaction_id, header_b);

    // CATEGORY3 = GROCERY: only header A.
    let grocery = service
        .get_transactions(
            2,
            None,
            None,
            Some("EXPENSE"),
            Some("FOOD"),
            Some("GROCERY"),
            None,
            None,
            None,
            false,
            1,
            50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(grocery.total_count, 1);
    assert_eq!(grocery.transactions[0].transaction_id, header_a);

    // Empty-string filter must be treated as "no filter".
    let empty = service
        .get_transactions(2, None, None, Some(""), Some(""), Some(""), None, None, None, false, 1, 50, "ja")
        .await
        .unwrap();
    assert_eq!(empty.total_count, 2);
}

/// Regression: an end-date filter of 'YYYY-MM-DD' used to string-compare
/// against 'YYYY-MM-DD HH:MM:SS' in TRANSACTION_DATE and silently drop
/// every same-day timestamp. The boundary day must be inclusive.
#[tokio::test]
async fn test_get_transactions_end_date_includes_boundary_day() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let mut request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-05-10 09:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    service.save_transaction_header(2, request.clone()).await.unwrap();

    request.transaction_date = "2024-05-15 12:00:00".to_string();
    service.save_transaction_header(2, request.clone()).await.unwrap();

    request.transaction_date = "2024-05-15 23:30:00".to_string();
    service.save_transaction_header(2, request.clone()).await.unwrap();

    request.transaction_date = "2024-05-16 08:00:00".to_string();
    service.save_transaction_header(2, request).await.unwrap();

    // end=2024-05-15 must include both same-day rows (12:00 and 23:30).
    let result = service
        .get_transactions(
            2,
            Some("2024-05-10"),
            Some("2024-05-15"),
            None, None, None, None, None, None,
            false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(result.total_count, 3);

    // Bare same-day range must return the two rows on that day.
    let single_day = service
        .get_transactions(
            2,
            Some("2024-05-15"),
            Some("2024-05-15"),
            None, None, None, None, None, None,
            false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(single_day.total_count, 2);

    // Datetime-form end must still work unchanged.
    let datetime_end = service
        .get_transactions(
            2,
            None,
            Some("2024-05-15 12:00:00"),
            None, None, None, None, None, None,
            false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(datetime_end.total_count, 2);
}

/// Regression: the keyword parameter used to be discarded (`let _ = keyword`),
/// leaving the search box a silent no-op. Keyword must substring-match
/// against memos on the header row and on any detail row of the header.
#[tokio::test]
async fn test_get_transactions_keyword_matches_header_and_detail_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    // Header A: memo on header only.
    let header_a = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-06-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some("駅前スーパーの牛乳".to_string()),
        is_scheduled: None,
    };
    let id_a = service.save_transaction_header(2, header_a).await.unwrap();

    // Header B: memo on detail only.
    let header_b = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-06-02 10:00:00".to_string(),
        total_amount: 500,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    let id_b = service.save_transaction_header(2, header_b).await.unwrap();
    let mut detail = basic_detail_request();
    detail.memo = Some("ヨーグルト特売".to_string());
    service.add_transaction_detail(2, id_b, detail).await.unwrap();

    // Header C: no memo at all — must never match.
    let header_c = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-06-03 10:00:00".to_string(),
        total_amount: 300,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    service.save_transaction_header(2, header_c).await.unwrap();

    // Keyword hits header memo only.
    let hit_header = service
        .get_transactions(
            2, None, None, None, None, None, None, None,
            Some("牛乳"), false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(hit_header.total_count, 1);
    assert_eq!(hit_header.transactions[0].transaction_id, id_a);

    // Keyword hits detail memo only.
    let hit_detail = service
        .get_transactions(
            2, None, None, None, None, None, None, None,
            Some("特売"), false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(hit_detail.total_count, 1);
    assert_eq!(hit_detail.transactions[0].transaction_id, id_b);

    // No match returns no rows.
    let miss = service
        .get_transactions(
            2, None, None, None, None, None, None, None,
            Some("ダミー"), false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(miss.total_count, 0);

    // Whitespace-only keyword is treated as no filter.
    let whitespace = service
        .get_transactions(
            2, None, None, None, None, None, None, None,
            Some("   "), false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(whitespace.total_count, 3);

    // LIKE metacharacter '%' must be escaped — it should match literally,
    // not as a wildcard.
    let percent_miss = service
        .get_transactions(
            2, None, None, None, None, None, None, None,
            Some("%"), false, 1, 50,
            "ja",
        )
        .await
        .unwrap();
    assert_eq!(percent_miss.total_count, 0);
}

#[tokio::test]
async fn test_get_transactions_excludes_scheduled_by_default() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    // Create an actual transaction
    let request_actual = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-02-01 10:00:00".to_string(),
        total_amount: 1000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: None,
    };
    service.save_transaction_header(2, request_actual).await.unwrap();

    // Create a scheduled transaction
    let request_scheduled = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-02-02 10:00:00".to_string(),
        total_amount: 2000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: None,
        is_scheduled: Some(1),
    };
    service.save_transaction_header(2, request_scheduled).await.unwrap();

    // Default: exclude scheduled
    let result = service.get_transactions(
        2, None, None, None, None, None, None, None, None, false, 1, 50, "ja"
    ).await.unwrap();
    assert_eq!(result.total_count, 1);

    // Include scheduled
    let result = service.get_transactions(
        2, None, None, None, None, None, None, None, None, true, 1, 50, "ja"
    ).await.unwrap();
    assert_eq!(result.total_count, 2);
}

// Issue #37 — bounded-field length checks must count characters, not bytes.
// Japanese characters are 3 bytes in UTF-8; the previous `.len()` check
// capped Japanese input at ~MAX/3 characters even though the message said
// "MAX characters or less".

#[tokio::test]
async fn test_item_name_accepts_max_chars_of_multibyte_input() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // 200 Japanese characters = 600 bytes — would have been rejected by
    // the old byte-based check, must pass the new character-based check.
    let item_name: String = "あ".repeat(consts::MAX_ITEM_NAME_LEN);
    let mut request = basic_detail_request();
    request.item_name = item_name;

    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_ok(), "expected MAX_ITEM_NAME_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_item_name_rejects_over_max_chars_of_multibyte_input() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let item_name: String = "あ".repeat(consts::MAX_ITEM_NAME_LEN + 1);
    let mut request = basic_detail_request();
    request.item_name = item_name;

    let err = service.add_transaction_detail(2, transaction_id, request).await.unwrap_err();
    match err {
        TransactionError::ValidationError(message) => {
            assert!(message.contains(&consts::MAX_ITEM_NAME_LEN.to_string()),
                "error message should reference the limit: {}", message);
        }
        other => panic!("expected ValidationError, got {:?}", other),
    }
}

#[tokio::test]
async fn test_memo_accepts_max_chars_of_multibyte_input() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let memo: String = "あ".repeat(consts::MAX_MEMO_LEN);
    let mut request = basic_detail_request();
    request.memo = Some(memo);

    let result = service.add_transaction_detail(2, transaction_id, request).await;
    assert!(result.is_ok(), "expected MAX_MEMO_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_memo_rejects_over_max_chars_of_multibyte_input() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let memo: String = "あ".repeat(consts::MAX_MEMO_LEN + 1);
    let mut request = basic_detail_request();
    request.memo = Some(memo);

    let err = service.add_transaction_detail(2, transaction_id, request).await.unwrap_err();
    match err {
        TransactionError::ValidationError(message) => {
            assert!(message.contains(&consts::MAX_MEMO_LEN.to_string()),
                "error message should reference the limit: {}", message);
        }
        other => panic!("expected ValidationError, got {:?}", other),
    }
}

// v2.6.0 master integration: product_id round-trip on TRANSACTIONS_DETAIL

/// Helper: seed a manufacturer + product into the test pool and return
/// (manufacturer_id, product_id). Reused by the master-integration tests.
async fn seed_master_pair(pool: &sqlx::SqlitePool) -> (i64, i64) {
    let manuf_result = sqlx::query(sql_queries::MANUFACTURER_INSERT)
        .bind(2_i64)
        .bind("ニッスイ")
        .bind::<Option<&str>>(None)
        .bind(1_i64)
        .bind(0_i64)
        .execute(pool)
        .await
        .unwrap();
    let manufacturer_id = manuf_result.last_insert_rowid();

    let prod_result = sqlx::query(sql_queries::PRODUCT_INSERT)
        .bind(2_i64)
        .bind("サバ缶")
        .bind(Some(manufacturer_id))
        .bind::<Option<&str>>(None)
        .bind(1_i64)
        .bind(0_i64)
        .execute(pool)
        .await
        .unwrap();
    (manufacturer_id, prod_result.last_insert_rowid())
}

#[tokio::test]
async fn test_add_detail_with_product_id_round_trips() {
    let pool = setup_test_db().await;
    let (_, product_id) = seed_master_pair(&pool).await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    let mut request = basic_detail_request();
    request.product_id = Some(product_id);
    let detail_id = service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].detail_id, detail_id);
    assert_eq!(details[0].product_id, Some(product_id));
    assert_eq!(details[0].product_name.as_deref(), Some("サバ缶"));
    assert_eq!(details[0].manufacturer_name.as_deref(), Some("ニッスイ"));
}

#[tokio::test]
async fn test_add_detail_without_product_id_yields_free_text_row() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // Default basic_detail_request has product_id: None
    let request = basic_detail_request();
    service.add_transaction_detail(2, transaction_id, request).await.unwrap();

    let details = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].product_id, None);
    assert_eq!(details[0].product_name, None);
    assert_eq!(details[0].manufacturer_name, None);
}

#[tokio::test]
async fn test_update_detail_can_set_then_clear_product_id() {
    let pool = setup_test_db().await;
    let (_, product_id) = seed_master_pair(&pool).await;
    let service = TransactionService::new(pool);
    let transaction_id = create_test_header(&service).await;

    // Start as free text
    let detail_id = service.add_transaction_detail(2, transaction_id, basic_detail_request()).await.unwrap();

    // Promote to product-linked
    let mut linked = basic_detail_request();
    linked.product_id = Some(product_id);
    service.update_transaction_detail(2, detail_id, linked).await.unwrap();
    let after_link = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(after_link[0].product_id, Some(product_id));

    // Demote back to free text (user typed over the master link)
    let mut unlinked = basic_detail_request();
    unlinked.product_id = None;
    service.update_transaction_detail(2, detail_id, unlinked).await.unwrap();
    let after_unlink = service.get_transaction_details(2, transaction_id, "ja").await.unwrap();
    assert_eq!(after_unlink[0].product_id, None);
}

/// Set up a Header/Detail pair that share a MEMO_ID because
/// `get_memo_id_for_update` reused the detail's memo row via
/// `MEMO_FIND_BY_TEXT`. Returns (header_a_id, detail_a_id, header_b_id,
/// shared_memo_id).
async fn seed_shared_memo(
    service: &TransactionService,
    text: &str,
) -> (i64, i64, i64, i64) {
    let header_a_id = create_test_header(service).await;
    let mut detail_request = basic_detail_request();
    detail_request.memo = Some(text.to_string());
    let detail_a_id = service
        .add_transaction_detail(2, header_a_id, detail_request)
        .await
        .unwrap();
    let shared_memo_id = service
        .get_transaction_details(2, header_a_id, "ja")
        .await
        .unwrap()[0]
        .memo_id
        .unwrap();

    let header_b_id = create_test_header(service).await;
    let update_request = SaveTransactionRequest {
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "CASH".to_string(),
        to_account_code: "BANK".to_string(),
        transaction_date: "2024-01-01 10:00:00".to_string(),
        total_amount: 10000,
        tax_rounding_type: consts::TAX_ROUND_DOWN,
        tax_included_type: consts::TAX_EXCLUDED,
        memo: Some(text.to_string()),
        is_scheduled: None,
    };
    service
        .update_transaction_header(2, header_b_id, update_request)
        .await
        .unwrap();
    let header_b = service
        .get_transaction_header_with_info(2, header_b_id)
        .await
        .unwrap();
    assert_eq!(header_b.memo_id, Some(shared_memo_id),
        "sanity: header update must reuse detail's memo row");

    (header_a_id, detail_a_id, header_b_id, shared_memo_id)
}

/// Regression for Fable 5 review item 5. When a header and a detail
/// share the same MEMO_ID (via MEMO_FIND_BY_TEXT reuse on header
/// update), editing the detail's memo used to mutate the row in place
/// and silently change the header's memo too.
#[tokio::test]
async fn test_update_detail_memo_does_not_corrupt_shared_header_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let (header_a_id, detail_a_id, header_b_id, shared_memo_id) =
        seed_shared_memo(&service, "shared_text").await;

    let mut edit = basic_detail_request();
    edit.memo = Some("changed_by_detail".to_string());
    service
        .update_transaction_detail(2, detail_a_id, edit)
        .await
        .unwrap();

    // Header B's memo must not have moved.
    let header_b_after = service
        .get_transaction_header_with_info(2, header_b_id)
        .await
        .unwrap();
    assert_eq!(header_b_after.memo_id, Some(shared_memo_id));
    assert_eq!(header_b_after.memo_text.as_deref(), Some("shared_text"));

    // Detail A's memo must have been redirected to a fresh row.
    let details_a_after = service
        .get_transaction_details(2, header_a_id, "ja")
        .await
        .unwrap();
    assert_eq!(details_a_after[0].memo_text.as_deref(), Some("changed_by_detail"));
    assert_ne!(details_a_after[0].memo_id.unwrap(), shared_memo_id);
}

/// Regression for Fable 5 review item 5. Deleting a detail whose
/// MEMO_ID is shared with a header used to unconditionally DELETE
/// the memo row and leave the header's MEMO_ID dangling.
#[tokio::test]
async fn test_delete_detail_preserves_memo_still_referenced_by_header() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());
    let (_header_a_id, detail_a_id, header_b_id, shared_memo_id) =
        seed_shared_memo(&service, "shared").await;

    service.delete_transaction_detail(2, detail_a_id).await.unwrap();

    let still_there: Option<String> =
        sqlx::query_scalar("SELECT MEMO_TEXT FROM MEMOS WHERE MEMO_ID = ?")
            .bind(shared_memo_id)
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert_eq!(still_there.as_deref(), Some("shared"));

    let header_b_after = service
        .get_transaction_header_with_info(2, header_b_id)
        .await
        .unwrap();
    assert_eq!(header_b_after.memo_text.as_deref(), Some("shared"));
}

/// A memo used only by one detail (no sharing) must still be updated
/// in place — the sharing check should not force a redundant row.
#[tokio::test]
async fn test_update_detail_memo_updates_in_place_when_not_shared() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let header_id = create_test_header(&service).await;
    let mut detail_request = basic_detail_request();
    detail_request.memo = Some("first".to_string());
    let detail_id = service
        .add_transaction_detail(2, header_id, detail_request)
        .await
        .unwrap();
    let original_memo_id = service
        .get_transaction_details(2, header_id, "ja")
        .await
        .unwrap()[0]
        .memo_id
        .unwrap();

    let mut edit = basic_detail_request();
    edit.memo = Some("second".to_string());
    service.update_transaction_detail(2, detail_id, edit).await.unwrap();

    let after = service.get_transaction_details(2, header_id, "ja").await.unwrap();
    assert_eq!(after[0].memo_text.as_deref(), Some("second"));
    assert_eq!(after[0].memo_id, Some(original_memo_id));
}

/// A memo used only by one detail must be deleted when the detail
/// is removed (no orphaned rows).
#[tokio::test]
async fn test_delete_detail_removes_orphaned_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());

    let header_id = create_test_header(&service).await;
    let mut detail_request = basic_detail_request();
    detail_request.memo = Some("lonely".to_string());
    let detail_id = service
        .add_transaction_detail(2, header_id, detail_request)
        .await
        .unwrap();
    let memo_id = service
        .get_transaction_details(2, header_id, "ja")
        .await
        .unwrap()[0]
        .memo_id
        .unwrap();

    service.delete_transaction_detail(2, detail_id).await.unwrap();

    let leftover: Option<String> =
        sqlx::query_scalar("SELECT MEMO_TEXT FROM MEMOS WHERE MEMO_ID = ?")
            .bind(memo_id)
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert!(leftover.is_none(), "orphaned memo should have been deleted");
}

/// Clearing a shared detail's memo must release only this detail's
/// reference — the header that shares the MEMO_ID must keep its text.
#[tokio::test]
async fn test_clear_detail_memo_does_not_delete_memo_still_used_by_header() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());
    let (_header_a_id, detail_a_id, header_b_id, shared_memo_id) =
        seed_shared_memo(&service, "keep_me").await;

    let mut cleared = basic_detail_request();
    cleared.memo = Some("".to_string());
    service
        .update_transaction_detail(2, detail_a_id, cleared)
        .await
        .unwrap();

    let still_there: Option<String> =
        sqlx::query_scalar("SELECT MEMO_TEXT FROM MEMOS WHERE MEMO_ID = ?")
            .bind(shared_memo_id)
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert_eq!(still_there.as_deref(), Some("keep_me"));

    let header_b_after = service
        .get_transaction_header_with_info(2, header_b_id)
        .await
        .unwrap();
    assert_eq!(header_b_after.memo_text.as_deref(), Some("keep_me"));
}

/// Insert a minimal RECURRING_RULES row that references `memo_id`.
/// Used to reproduce sharing between a recurring rule and a
/// transaction detail — MEMO_COUNT_USAGE must count this row.
async fn seed_recurring_rule_referencing_memo(pool: &SqlitePool, memo_id: i64) -> i64 {
    let result = sqlx::query(
        "INSERT INTO RECURRING_RULES (
                USER_ID, PERIOD_UNIT, PERIOD_INTERVAL,
                START_DATE, END_DATE,
                CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE,
                TOTAL_AMOUNT, TAX_INCLUDED_TYPE, MEMO_ID
            ) VALUES (2, 'MONTHLY', 1, '2024-01-01', '2024-12-31',
                      'EXPENSE', 'CASH', 'BANK', 1000, 1, ?)",
    )
    .bind(memo_id)
    .execute(pool)
    .await
    .unwrap();
    result.last_insert_rowid()
}

/// Regression for Devin review of PR #82. When a detail's MEMO_ID is
/// shared with a RECURRING_RULES row (which happens naturally because
/// generated occurrences copy the rule's MEMO_ID), editing the detail's
/// memo used to rewrite the recurring rule's memo too — MEMO_COUNT_USAGE
/// only counted TRANSACTIONS_HEADER / _DETAIL and missed the rule.
#[tokio::test]
async fn test_update_detail_memo_does_not_corrupt_recurring_rule_memo() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());

    let header_id = create_test_header(&service).await;
    let mut detail_request = basic_detail_request();
    detail_request.memo = Some("shared_with_recurring".to_string());
    let detail_id = service
        .add_transaction_detail(2, header_id, detail_request)
        .await
        .unwrap();
    let shared_memo_id = service
        .get_transaction_details(2, header_id, "ja")
        .await
        .unwrap()[0]
        .memo_id
        .unwrap();

    // Recurring rule also references this memo.
    seed_recurring_rule_referencing_memo(&pool, shared_memo_id).await;

    let mut edit = basic_detail_request();
    edit.memo = Some("edited_via_detail".to_string());
    service.update_transaction_detail(2, detail_id, edit).await.unwrap();

    // The recurring rule's memo text must remain untouched.
    let rule_memo: Option<String> =
        sqlx::query_scalar("SELECT MEMO_TEXT FROM MEMOS WHERE MEMO_ID = ?")
            .bind(shared_memo_id)
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert_eq!(rule_memo.as_deref(), Some("shared_with_recurring"));

    // Detail has been redirected to a fresh memo.
    let after = service.get_transaction_details(2, header_id, "ja").await.unwrap();
    assert_eq!(after[0].memo_text.as_deref(), Some("edited_via_detail"));
    assert_ne!(after[0].memo_id.unwrap(), shared_memo_id);
}

/// Regression for Devin review of PR #82. Deleting a detail whose
/// MEMO_ID is shared with a RECURRING_RULES row used to unconditionally
/// DELETE the memo row (and under production FK enforcement, blow up
/// with FOREIGN KEY constraint failed).
#[tokio::test]
async fn test_delete_detail_preserves_memo_still_referenced_by_recurring_rule() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());

    let header_id = create_test_header(&service).await;
    let mut detail_request = basic_detail_request();
    detail_request.memo = Some("keep_for_rule".to_string());
    let detail_id = service
        .add_transaction_detail(2, header_id, detail_request)
        .await
        .unwrap();
    let shared_memo_id = service
        .get_transaction_details(2, header_id, "ja")
        .await
        .unwrap()[0]
        .memo_id
        .unwrap();

    seed_recurring_rule_referencing_memo(&pool, shared_memo_id).await;

    service.delete_transaction_detail(2, detail_id).await.unwrap();

    let still_there: Option<String> =
        sqlx::query_scalar("SELECT MEMO_TEXT FROM MEMOS WHERE MEMO_ID = ?")
            .bind(shared_memo_id)
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert_eq!(still_there.as_deref(), Some("keep_for_rule"));
}

/// Regression for Devin review of PR #82. Under production settings
/// (`PRAGMA foreign_keys = ON`), clearing a detail's memo used to fail
/// with FOREIGN KEY constraint failed because MEMO_DELETE ran before
/// the DETAIL UPDATE released the reference. Prior tests missed this
/// because the default test schema did not declare the MEMOS FK and
/// FK enforcement was off.
#[tokio::test]
async fn test_clear_detail_memo_succeeds_under_foreign_keys_on() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool);

    let header_id = create_test_header(&service).await;
    let mut with_memo = basic_detail_request();
    with_memo.memo = Some("to_clear".to_string());
    let detail_id = service
        .add_transaction_detail(2, header_id, with_memo)
        .await
        .unwrap();

    let mut cleared = basic_detail_request();
    cleared.memo = Some("".to_string());
    service
        .update_transaction_detail(2, detail_id, cleared)
        .await
        .expect("clearing memo must not violate the MEMOS foreign key");

    let after = service.get_transaction_details(2, header_id, "ja").await.unwrap();
    assert!(after[0].memo_id.is_none());
    assert!(after[0].memo_text.is_none());
}

/// Fable-5 review #12 — before the fix, `add_transaction_detail` did
/// not check that the parent `transaction_id` belonged to `user_id`.
/// The FK on TRANSACTIONS_DETAIL.TRANSACTION_ID only requires the
/// header row to exist; a direct `invoke` from user B with user A's
/// transaction_id would attach B's detail to A's header. Now `add`
/// mirrors the fetch+ok_or(NotFound) contract that update/delete
/// already used.
///
/// Note: this test uses `setup_test_db()`, whose schema does not
/// enforce the TRANSACTIONS_DETAIL → TRANSACTIONS_HEADER foreign
/// key. That's the exact condition under which the pre-fix code
/// would have happily inserted a foreign-owned detail — production
/// enforces the FK but only on the shape of the reference, not on
/// USER_ID, so the same cross-owner attach happens there too.
#[tokio::test]
async fn test_add_detail_rejects_foreign_transaction_id() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    // create_test_header seeds user_id = 2.
    let header_id_of_user_2 = create_test_header(&service).await;

    // A different user (user_id = 3) tries to attach a detail to user
    // 2's header. Must be rejected as NotFound before any INSERT or
    // MEMO_INSERT runs.
    let attempt = service
        .add_transaction_detail(3, header_id_of_user_2, basic_detail_request())
        .await;

    assert!(
        matches!(attempt, Err(TransactionError::NotFound)),
        "cross-owner attach must return NotFound, got: {:?}",
        attempt
    );

    // User 2 (the actual owner) can still add a detail to the same
    // header, confirming the ownership check does not over-block.
    service
        .add_transaction_detail(2, header_id_of_user_2, basic_detail_request())
        .await
        .expect("owner should be able to add a detail to their own header");
}

/// Attempting to add a detail to a transaction_id that does not exist
/// at all must also return NotFound rather than surface a generic
/// sqlx error (the pre-fix code would trip the FK later, giving a
/// less legible message; without any FK, it would insert silently).
#[tokio::test]
async fn test_add_detail_rejects_nonexistent_transaction_id() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);

    let attempt = service
        .add_transaction_detail(2, 999_999, basic_detail_request())
        .await;

    assert!(
        matches!(attempt, Err(TransactionError::NotFound)),
        "nonexistent parent must return NotFound, got: {:?}",
        attempt
    );
}

/// Fable-5 review #7 — `add_transaction_detail` used to
/// unconditionally `MEMO_INSERT` every time it saw a memo, so
/// two details with the same memo text ended up with distinct
/// MEMOS rows. The "shared memo" branch in
/// `update_transaction_detail` then never fired for adds — a
/// user editing one row's memo did not update the other row that
/// looked like it shared the text. The add path now routes
/// through `get_or_create_memo_id_in_tx` and dedups against
/// existing memo text for the same user.
#[tokio::test]
async fn test_add_detail_dedupes_memo_text_across_multiple_adds() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());
    let header_id = create_test_header(&service).await;

    // Two adds with the same memo body for the same user.
    let mut request_a = basic_detail_request();
    request_a.memo = Some("shared memo".to_string());
    let mut request_b = basic_detail_request();
    request_b.memo = Some("shared memo".to_string());

    service.add_transaction_detail(2, header_id, request_a).await.unwrap();
    service.add_transaction_detail(2, header_id, request_b).await.unwrap();

    // Both detail rows should reference the same MEMO_ID.
    let memo_ids: Vec<i64> = sqlx::query_scalar(
        sql_queries::TEST_ADD_DETAIL_SELECT_MEMO_IDS_BY_TRANSACTION,
    )
    .bind(header_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(memo_ids.len(), 2, "both details must carry a MEMO_ID");
    assert_eq!(memo_ids[0], memo_ids[1], "second add must reuse the first add's MEMO_ID");

    // Only one MEMOS row exists with that text — no duplicate insert.
    let memo_row_count: i64 = sqlx::query_scalar(
        sql_queries::TEST_ADD_DETAIL_COUNT_MEMOS_BY_TEXT,
    )
    .bind(2i64)
    .bind("shared memo")
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(memo_row_count, 1, "MEMOS must not carry a duplicate row for the same text");
}

/// Fable-5 review #7 companion — a detail add for a memo text
/// that the parent HEADER (or any other row) already references
/// must reuse that row's MEMO_ID, not mint a new one. This makes
/// the "shared memo" contract in `update_transaction_detail`
/// (which allocates a fresh row when it detects a shared memo)
/// actually reachable from adds too.
#[tokio::test]
async fn test_add_detail_reuses_memo_shared_with_header() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool.clone());

    // Header carrying its own memo (create_test_header sets no
    // memo by default, so seed one directly). Reuse the existing
    // helper to get a valid header, then attach a MEMO row and
    // point the header at it.
    let header_id = create_test_header(&service).await;
    let memo_id: i64 = sqlx::query(sql_queries::TEST_ADD_DETAIL_INSERT_MEMO_RETURNING_ID)
        .bind(2i64)
        .bind("shared with header")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    sqlx::query(sql_queries::TEST_ADD_DETAIL_UPDATE_HEADER_MEMO_ID)
        .bind(memo_id)
        .bind(header_id)
        .execute(&pool)
        .await
        .unwrap();

    // Add a detail typing that same memo text.
    let mut request = basic_detail_request();
    request.memo = Some("shared with header".to_string());
    let detail_id = service.add_transaction_detail(2, header_id, request).await.unwrap();

    // Detail must reference the pre-existing MEMO_ID, not a fresh one.
    let detail_memo_id: Option<i64> = sqlx::query_scalar(
        sql_queries::TEST_ADD_DETAIL_SELECT_DETAIL_MEMO_ID,
    )
    .bind(detail_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(detail_memo_id, Some(memo_id));

    // Still one MEMOS row for that text (no duplicate).
    let memo_row_count: i64 = sqlx::query_scalar(
        sql_queries::TEST_ADD_DETAIL_COUNT_MEMOS_BY_TEXT,
    )
    .bind(2i64)
    .bind("shared with header")
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(memo_row_count, 1);
}

/// Fable-5 review #7 (atomicity side) — the MEMO insert and the
/// TRANSACTIONS_DETAIL insert share a transaction, so a failure
/// in the DETAIL_INSERT rolls the MEMO insert back too. This pin
/// targets that behaviour deterministically by driving the
/// DETAIL_INSERT into a real FK violation *after* the ownership
/// guard has passed and the tx has already opened:
/// `TRANSACTIONS_DETAIL` has a composite FK
/// `(USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE)`.
/// Passing a CATEGORY1_CODE that doesn't exist in the fixture
/// (`"DOES_NOT_EXIST"`) sails through the parent-header
/// existence check, opens the tx, inserts the MEMO row, then
/// trips the FK on the DETAIL_INSERT. Post-fix the tx rolls
/// back and the MEMOS table is untouched; the pre-fix code
/// would have left the "leak-me" row behind because the MEMO
/// insert had already committed on its own connection.
#[tokio::test]
async fn test_add_detail_failure_rolls_back_memo_insert_in_same_tx() {
    // Use the FK-enforcing pool so the composite FK on
    // TRANSACTIONS_DETAIL.(USER_ID, CATEGORY1_CODE) actually
    // fires — the default `setup_test_db()` leaves PRAGMA
    // foreign_keys OFF, which would let the bad CATEGORY1_CODE
    // slip through and defeat the test.
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let valid_header_id = create_test_header(&service).await;

    let mut request = basic_detail_request();
    request.memo = Some("leak-me".to_string());
    // CATEGORY1_CODE not present in the fixture — FK on
    // TRANSACTIONS_DETAIL.(USER_ID, CATEGORY1_CODE) fails on the
    // DETAIL_INSERT *inside* the tx, after the memo has been
    // written but before commit.
    request.category1_code = "DOES_NOT_EXIST".to_string();

    let result = service
        .add_transaction_detail(2, valid_header_id, request)
        .await;
    assert!(
        result.is_err(),
        "DETAIL_INSERT must fail on the missing CATEGORY1_CODE FK, got: {:?}",
        result,
    );

    let leaked: i64 = sqlx::query_scalar(sql_queries::TEST_ADD_DETAIL_COUNT_MEMOS_ORPHAN)
        .bind("leak-me")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        leaked, 0,
        "MEMO insert must roll back with the failed DETAIL_INSERT — no orphan row",
    );
}

// ---- From<TransactionError> for ApiError ----------------------------
// These tests pin the wire codes that the frontend classifier
// (`res/js/transaction-management.js` / `transaction-detail-management.js`
// — `err.code` branching) matches on. If a variant is renamed here or in
// api_error.rs, the JS side stops classifying its errors — hence the
// assertions on the stable `ApiError::CODE_*` constants. Mirrors the
// RecurringError / CategoryError / UserManagementError precedent
// (PR #100/#101/#103).

#[test]
fn not_found_maps_to_not_found_code_with_transaction_entity() {
    let err: ApiError = TransactionError::NotFound.into();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("transaction"));
}

#[test]
fn validation_preserves_message_and_omits_entity() {
    let err: ApiError = TransactionError::ValidationError(
        "Item name must be 64 characters or less".to_string(),
    )
    .into();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("64 characters"));
    assert!(err.entity.is_none());
}

#[test]
fn database_error_maps_to_database_code() {
    let err: ApiError = TransactionError::DatabaseError("no such table".to_string()).into();
    assert_eq!(err.code, ApiError::CODE_DATABASE);
    assert!(err.entity.is_none());
}

/// CodeRabbit on #127 — pin the wire code for
/// `TransferSameAccount` so a future refactor that folds it back
/// into `ApiError::validation(...)` (or renames the code string)
/// trips this test instead of silently degrading the frontend to
/// the generic English fallback. The `entity` stays `None` because
/// the failure is about the transfer relation, not a named row.
#[test]
fn transfer_same_account_maps_to_stable_wire_code_and_omits_entity() {
    let err: ApiError = TransactionError::TransferSameAccount.into();
    assert_eq!(err.code, ApiError::CODE_TRANSFER_SAME_ACCOUNT);
    assert_eq!(err.code, "transfer_same_account");
    assert!(err.entity.is_none());
}

#[test]
fn field_needle_message_survives_conversion_for_frontend_routing() {
    // The transaction-management / transaction-detail-management screens
    // dispatch bounded-field validation errors to the right input by
    // checking `err.message.startsWith(...)` after gating on
    // `err.code === 'validation'`. That contract needs the two leading
    // needles (`"Item name must be"`, `"Memo must be"`) to reach the
    // wire verbatim — this test pins that.
    for needle in ["Item name must be", "Memo must be"] {
        let message = format!("{} 64 characters or less", needle);
        let err: ApiError = TransactionError::ValidationError(message.clone()).into();
        assert_eq!(err.code, ApiError::CODE_VALIDATION);
        assert!(
            err.message.starts_with(needle),
            "wire message `{}` must start with `{}` for frontend field routing",
            err.message,
            needle
        );
    }
}

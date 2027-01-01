//! Transaction cancellation: an actual expense cancelled as a whole.
//!
//! `cancel_transaction` creates the refund (an INCOME of the same total, into
//! the account the expense was paid from) and records the pair in
//! TRANSACTION_CANCELLATIONS. Partial refunds are not supported. The pair is
//! locked against edits that would break "a whole refund of the expense",
//! deleting the refund undoes the cancellation, and deleting the expense
//! takes its refund with it. Aggregation exclusion is tested with the
//! aggregation queries (src/services/unit_tests/aggregation.rs).
//!
//! Lives under the transaction latent-audit module to share its schema and
//! HOME sandbox helpers.

use super::*;

const EXPENSE_DATE: &str = "2024-01-01 10:00:00";
const REFUND_DATE: &str = "2024-01-05 09:00:00";

async fn expense(service: &TransactionService, total: i64) -> i64 {
    service
        .save_transaction_header(USER, header_request(total, consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED))
        .await
        .unwrap()
}

/// The header as the edit window would send it back unchanged.
fn unchanged(h: &TransactionHeader) -> SaveTransactionRequest {
    SaveTransactionRequest {
        shop_id: h.shop_id,
        category1_code: h.category1_code.clone(),
        from_account_code: h.from_account_code.clone(),
        to_account_code: h.to_account_code.clone(),
        transaction_date: h.transaction_date.clone(),
        total_amount: h.total_amount,
        tax_rounding_type: h.tax_rounding_type,
        tax_included_type: h.tax_included_type,
        memo: None,
        is_scheduled: Some(h.is_scheduled),
    }
}

async fn pair_count(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM TRANSACTION_CANCELLATIONS")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn header_exists(pool: &SqlitePool, transaction_id: i64) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM TRANSACTIONS_HEADER WHERE TRANSACTION_ID = ?")
        .bind(transaction_id)
        .fetch_one(pool)
        .await
        .unwrap()
        == 1
}

// ----------------------------------------------------------------------------
// Registering a cancellation
// ----------------------------------------------------------------------------

#[tokio::test]
async fn should_create_a_whole_refund_into_the_paying_account_when_an_expense_is_cancelled() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;

    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    let refund = service.get_transaction_header(USER, refund_id).await.unwrap();
    assert_eq!(refund.category1_code, "INCOME");
    assert_eq!(refund.to_account_code, "CASH", "the refund goes back to the account the expense was paid from");
    assert_eq!(refund.from_account_code, consts::NONE_ACCOUNT_CODE);
    assert_eq!(refund.total_amount, 10000, "a cancellation refunds the whole total");
    assert_eq!(refund.transaction_date, REFUND_DATE);
    assert_eq!(refund.is_scheduled, 0);
    assert_eq!(pair_count(&pool).await, 1);
}

#[tokio::test]
async fn should_mark_both_rows_with_their_role_when_the_list_and_the_edit_window_read_a_pair() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool);
    let expense_id = expense(&service, 10000).await;
    let other_id = expense(&service, 500).await;
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    let list = service
        .get_transactions(USER, None, None, None, None, None, None, None, None, false, 1, 50, "ja")
        .await
        .unwrap();
    let role_of = |id: i64| {
        list.transactions
            .iter()
            .find(|t| t.transaction_id == id)
            .and_then(|t| t.cancel_role.clone())
    };
    assert_eq!(role_of(expense_id).as_deref(), Some("expense"));
    assert_eq!(role_of(refund_id).as_deref(), Some("refund"));
    assert_eq!(role_of(other_id), None);

    let expense_info = service.get_transaction_header_with_info(USER, expense_id).await.unwrap();
    assert_eq!(expense_info.cancel_role.as_deref(), Some("expense"));
    assert_eq!(expense_info.cancel_partner_date.as_deref(), Some(REFUND_DATE));
    let refund_info = service.get_transaction_header_with_info(USER, refund_id).await.unwrap();
    assert_eq!(refund_info.cancel_role.as_deref(), Some("refund"));
    assert_eq!(refund_info.cancel_partner_date.as_deref(), Some(EXPENSE_DATE));
}

#[tokio::test]
async fn should_refuse_to_cancel_when_the_transaction_is_not_an_expense() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let mut income = header_request(3000, consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED);
    income.category1_code = "INCOME".to_string();
    income.from_account_code = consts::NONE_ACCOUNT_CODE.to_string();
    income.to_account_code = "BANK".to_string();
    let income_id = service.save_transaction_header(USER, income).await.unwrap();

    let result = service.cancel_transaction(USER, income_id, REFUND_DATE).await;
    assert!(matches!(result, Err(TransactionError::CancellationNotAllowed)), "{:?}", result);
    assert_eq!(pair_count(&pool).await, 0);
}

#[tokio::test]
async fn should_refuse_to_cancel_when_the_expense_is_scheduled() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let mut scheduled = header_request(3000, consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED);
    scheduled.is_scheduled = Some(1);
    let scheduled_id = service.save_transaction_header(USER, scheduled).await.unwrap();

    let result = service.cancel_transaction(USER, scheduled_id, REFUND_DATE).await;
    assert!(matches!(result, Err(TransactionError::CancellationNotAllowed)), "{:?}", result);
}

#[tokio::test]
async fn should_refuse_to_cancel_again_when_the_expense_or_its_refund_is_already_in_a_pair() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    let again = service.cancel_transaction(USER, expense_id, REFUND_DATE).await;
    assert!(matches!(again, Err(TransactionError::CancellationNotAllowed)), "{:?}", again);
    let refund = service.cancel_transaction(USER, refund_id, REFUND_DATE).await;
    assert!(matches!(refund, Err(TransactionError::CancellationNotAllowed)), "{:?}", refund);
    assert_eq!(pair_count(&pool).await, 1);
}

#[tokio::test]
async fn should_refuse_to_cancel_when_the_refund_date_is_before_the_expense() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;

    let result = service.cancel_transaction(USER, expense_id, "2023-12-31 23:59:59").await;
    assert!(matches!(result, Err(TransactionError::CancellationDateBeforeExpense)), "{:?}", result);
    // The same moment as the expense is allowed.
    service.cancel_transaction(USER, expense_id, EXPENSE_DATE).await.unwrap();
}

#[tokio::test]
async fn should_refuse_to_cancel_when_the_refund_date_is_malformed() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;

    let result = service.cancel_transaction(USER, expense_id, "2024-01-05T09:00").await;
    assert!(matches!(result, Err(TransactionError::ValidationError(_))), "{:?}", result);
    assert_eq!(pair_count(&pool).await, 0);
}

#[tokio::test]
async fn should_not_cancel_when_the_expense_belongs_to_another_user() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;

    let result = service.cancel_transaction(OTHER_USER, expense_id, REFUND_DATE).await;
    assert!(matches!(result, Err(TransactionError::NotFound)), "{:?}", result);
    assert_eq!(pair_count(&pool).await, 0);
}

// ----------------------------------------------------------------------------
// Edit lock
// ----------------------------------------------------------------------------

#[tokio::test]
async fn should_refuse_to_change_the_amount_category_or_account_when_the_transaction_is_in_a_pair() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();
    let current = service.get_transaction_header(USER, expense_id).await.unwrap();

    let mut amount = unchanged(&current);
    amount.total_amount = 9000;
    let mut account = unchanged(&current);
    account.from_account_code = "BANK".to_string();
    let mut scheduled = unchanged(&current);
    scheduled.is_scheduled = Some(1);
    for request in [amount, account, scheduled] {
        let result = service.update_transaction_header(USER, expense_id, request).await;
        assert!(matches!(result, Err(TransactionError::CancellationLocked)), "{:?}", result);
    }

    let refund = service.get_transaction_header(USER, refund_id).await.unwrap();
    let mut category = unchanged(&refund);
    category.category1_code = "EXPENSE".to_string();
    category.from_account_code = "CASH".to_string();
    let result = service.update_transaction_header(USER, refund_id, category).await;
    assert!(matches!(result, Err(TransactionError::CancellationLocked)), "{:?}", result);

    assert_eq!(service.get_transaction_header(USER, expense_id).await.unwrap().total_amount, 10000);
}

#[tokio::test]
async fn should_allow_a_memo_or_a_date_that_keeps_the_order_when_the_transaction_is_in_a_pair() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    let current = service.get_transaction_header(USER, expense_id).await.unwrap();
    let mut memo = unchanged(&current);
    memo.memo = Some("Cancelled at the shop".to_string());
    memo.transaction_date = "2024-01-02 10:00:00".to_string();
    service.update_transaction_header(USER, expense_id, memo).await.unwrap();

    let refund = service.get_transaction_header(USER, refund_id).await.unwrap();
    let mut later = unchanged(&refund);
    later.transaction_date = "2024-02-01 09:00:00".to_string();
    service.update_transaction_header(USER, refund_id, later).await.unwrap();
}

#[tokio::test]
async fn should_refuse_a_date_that_puts_the_refund_before_the_expense_when_either_is_edited() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    let current = service.get_transaction_header(USER, expense_id).await.unwrap();
    let mut late_expense = unchanged(&current);
    late_expense.transaction_date = "2024-01-06 10:00:00".to_string();
    let result = service.update_transaction_header(USER, expense_id, late_expense).await;
    assert!(matches!(result, Err(TransactionError::CancellationLocked)), "{:?}", result);

    let refund = service.get_transaction_header(USER, refund_id).await.unwrap();
    let mut early_refund = unchanged(&refund);
    early_refund.transaction_date = "2023-12-31 10:00:00".to_string();
    let result = service.update_transaction_header(USER, refund_id, early_refund).await;
    assert!(matches!(result, Err(TransactionError::CancellationLocked)), "{:?}", result);
}

#[tokio::test]
async fn should_refuse_a_new_total_from_the_details_prompt_when_the_transaction_is_in_a_pair() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;
    service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    let result = service.update_transaction_header_total(USER, expense_id, 9500).await;
    assert!(matches!(result, Err(TransactionError::CancellationLocked)), "{:?}", result);
    // Writing the same total is harmless.
    service.update_transaction_header_total(USER, expense_id, 10000).await.unwrap();
}

#[tokio::test]
async fn should_offer_no_recommended_total_when_the_expense_is_in_a_pair() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 2000).await;
    service
        .add_transaction_detail(USER, expense_id, detail_request(1000, 8, 80, Some(1080)))
        .await
        .unwrap();
    assert_eq!(service.compute_recommended_total(USER, expense_id).await.unwrap(), Some(1080));

    service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    assert_eq!(
        service.compute_recommended_total(USER, expense_id).await.unwrap(),
        None,
        "the locked total must not be offered an overwrite it would refuse",
    );
}

// ----------------------------------------------------------------------------
// Delete
// ----------------------------------------------------------------------------

#[tokio::test]
async fn should_undo_the_cancellation_and_keep_the_expense_when_the_refund_is_deleted() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    service.delete_transaction(USER, refund_id).await.unwrap();

    assert!(header_exists(&pool, expense_id).await);
    assert!(!header_exists(&pool, refund_id).await);
    assert_eq!(pair_count(&pool).await, 0);
    // Back to an ordinary expense: it can be edited and cancelled again.
    let current = service.get_transaction_header(USER, expense_id).await.unwrap();
    let mut amount = unchanged(&current);
    amount.total_amount = 9000;
    service.update_transaction_header(USER, expense_id, amount).await.unwrap();
}

#[tokio::test]
async fn should_delete_the_refund_too_when_the_cancelled_expense_is_deleted() {
    let pool = setup_test_db_with_foreign_keys().await;
    let service = TransactionService::new(pool.clone());
    let expense_id = expense(&service, 10000).await;
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    service.delete_transaction(USER, expense_id).await.unwrap();

    assert!(!header_exists(&pool, expense_id).await);
    assert!(!header_exists(&pool, refund_id).await, "the refund must not stay behind as a plain income");
    assert_eq!(pair_count(&pool).await, 0);
}

// ----------------------------------------------------------------------------
// Bulk recalculation
// ----------------------------------------------------------------------------

#[tokio::test]
async fn should_leave_both_totals_when_the_bulk_recalculation_reaches_a_cancelled_pair() {
    let (_home, pool) = sandboxed_file_db().await;
    let service = TransactionService::new(pool.clone());
    // The details add up to 1000 + 8% = 1080, the header says 2000: the
    // recalculation would overwrite an ordinary header's total with 1080.
    let expense_id = expense(&service, 2000).await;
    service
        .add_transaction_detail(USER, expense_id, detail_request(1000, 8, 80, Some(1080)))
        .await
        .unwrap();
    let refund_id = service.cancel_transaction(USER, expense_id, REFUND_DATE).await.unwrap();

    service.recalculate_all_transaction_totals(USER).await.unwrap();

    assert_eq!(header_cols(&pool, expense_id).await.0, 2000);
    assert_eq!(header_cols(&pool, refund_id).await.0, 2000);
}

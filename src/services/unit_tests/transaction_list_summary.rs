//! Transaction list description (摘要): the list returns the item name of
//! the first detail (the detail screen's order, lowest DETAIL_ID) and how
//! many details the transaction has, so the screen can show
//! "<item name> etc.".
//!
//! Lives under the transaction latent-audit module to share its schema
//! helpers.

use super::*;

async fn list(service: &TransactionService) -> Vec<Transaction> {
    service
        .get_transactions(USER, None, None, None, None, None, None, None, None, false, 1, 50, "ja")
        .await
        .unwrap()
        .transactions
}

fn named(item: &str) -> SaveTransactionDetailRequest {
    let mut request = detail_request(100, 10, 10, Some(110));
    request.item_name = item.to_string();
    request
}

#[tokio::test]
async fn should_return_the_first_detail_name_and_the_count_when_a_transaction_has_details() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = service
        .save_transaction_header(USER, header_request(330, consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED))
        .await
        .unwrap();
    for item in ["Milk", "Bread", "Eggs"] {
        service.add_transaction_detail(USER, transaction_id, named(item)).await.unwrap();
    }

    let rows = list(&service).await;
    let row = rows.iter().find(|t| t.transaction_id == transaction_id).expect("row");
    assert_eq!(row.first_item_name.as_deref(), Some("Milk"), "the first detail in DETAIL_ID order");
    assert_eq!(row.detail_count, 3);
}

#[tokio::test]
async fn should_return_no_item_name_and_zero_when_a_transaction_has_no_details() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let transaction_id = service
        .save_transaction_header(USER, header_request(500, consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED))
        .await
        .unwrap();

    let rows = list(&service).await;
    let row = rows.iter().find(|t| t.transaction_id == transaction_id).expect("row");
    assert_eq!(row.first_item_name, None);
    assert_eq!(row.detail_count, 0);
}

#[tokio::test]
async fn should_not_take_another_header_detail_when_two_transactions_have_details() {
    let pool = setup_test_db().await;
    let service = TransactionService::new(pool);
    let first = service
        .save_transaction_header(USER, header_request(110, consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED))
        .await
        .unwrap();
    let second = service
        .save_transaction_header(USER, header_request(110, consts::TAX_ROUND_DOWN, consts::TAX_EXCLUDED))
        .await
        .unwrap();
    service.add_transaction_detail(USER, first, named("Coffee")).await.unwrap();
    service.add_transaction_detail(USER, second, named("Tea")).await.unwrap();

    let rows = list(&service).await;
    let name_of = |id: i64| rows.iter().find(|t| t.transaction_id == id).and_then(|t| t.first_item_name.clone());
    assert_eq!(name_of(first).as_deref(), Some("Coffee"));
    assert_eq!(name_of(second).as_deref(), Some("Tea"));
}

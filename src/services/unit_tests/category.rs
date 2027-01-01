use super::*;
use crate::test_helpers::database::{init_db, TEST_DB_URL};

async fn setup_test_db() -> SqlitePool {
    let pool = init_db(TEST_DB_URL).await.unwrap();

    // Read and execute DDL from dbaccess.sql
    let sql_content = std::fs::read_to_string("res/sql/dbaccess.sql")
        .expect("Failed to read dbaccess.sql");
    
    // Remove comments and split by semicolon
    let mut current_statement = String::new();
    for line in sql_content.lines() {
        let trimmed = line.trim();
        // Skip comment-only lines
        if trimmed.starts_with("--") || trimmed.is_empty() {
            continue;
        }
        // Remove inline comments
        let line_without_comment = if let Some(pos) = line.find("--") {
            &line[..pos]
        } else {
            line
        };
        current_statement.push_str(line_without_comment);
        current_statement.push(' ');
        
        // If line ends with semicolon, execute the statement
        if line_without_comment.trim().ends_with(';') {
            let statement = current_statement.trim().trim_end_matches(';').trim();
            if !statement.is_empty() {
                sqlx::query(statement)
                    .execute(&pool)
                    .await
                    .unwrap_or_else(|e| panic!("Failed to execute SQL: {}\nError: {}", statement, e));
            }
            current_statement.clear();
        }
    }
    
    pool
}

async fn setup_category1(pool: &SqlitePool, user_id: i64) {
    // Insert CATEGORY1 - EXPENSE
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1)
        .bind(user_id)
        .bind("EXPENSE")
        .bind(1)
        .bind("Expense")
        .bind(0)
        .execute(pool)
        .await
        .unwrap();
    
    // Insert Japanese i18n for EXPENSE
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1_I18N)
        .bind(user_id)
        .bind("EXPENSE")
        .bind("ja")
        .bind("支出")
        .execute(pool)
        .await
        .unwrap();
    
    // Insert English i18n for EXPENSE
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1_I18N)
        .bind(user_id)
        .bind("EXPENSE")
        .bind("en")
        .bind("Expense")
        .execute(pool)
        .await
        .unwrap();
    
    // Insert CATEGORY1 - INCOME
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1)
        .bind(user_id)
        .bind("INCOME")
        .bind(2)
        .bind("Income")
        .bind(0)
        .execute(pool)
        .await
        .unwrap();
    
    // Insert Japanese i18n for INCOME
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1_I18N)
        .bind(user_id)
        .bind("INCOME")
        .bind("ja")
        .bind("収入")
        .execute(pool)
        .await
        .unwrap();
    
    // Insert English i18n for INCOME
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1_I18N)
        .bind(user_id)
        .bind("INCOME")
        .bind("en")
        .bind("Income")
        .execute(pool)
        .await
        .unwrap();
    
    // Insert CATEGORY1 - TRANSFER
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1)
        .bind(user_id)
        .bind("TRANSFER")
        .bind(3)
        .bind("Transfer")
        .bind(0)
        .execute(pool)
        .await
        .unwrap();
    
    // Insert Japanese i18n for TRANSFER
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1_I18N)
        .bind(user_id)
        .bind("TRANSFER")
        .bind("ja")
        .bind("振替")
        .execute(pool)
        .await
        .unwrap();
    
    // Insert English i18n for TRANSFER
    sqlx::query(sql_queries::TEST_CATEGORY_INSERT_CATEGORY1_I18N)
        .bind(user_id)
        .bind("TRANSFER")
        .bind("en")
        .bind("Transfer")
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_populate_default_categories() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 2;  // Use a different user_id
    
    // populate_default_categories creates CATEGORY1 automatically
    // No need to call setup_category1
    
    // Populate default categories
    let result = service.populate_default_categories(user_id).await;
    assert!(result.is_ok(), "Failed to populate categories: {:?}", result.err());
    
    // Verify CATEGORY2 records were created
    let category2_count: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_COUNT)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(category2_count > 0, "No CATEGORY2 records created");
    assert_eq!(category2_count, 20, "Expected 20 CATEGORY2 records");
    
    // Verify CATEGORY3 records were created
    let category3_count: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY3_COUNT)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(category3_count > 0, "No CATEGORY3 records created");
    assert_eq!(category3_count, 126, "Expected 126 CATEGORY3 records");
    
    // Verify I18N records were created (both Japanese and English)
    let category2_i18n_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM CATEGORY2_I18N WHERE USER_ID = ?")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(category2_i18n_count > 0, "No CATEGORY2_I18N records created");
    assert_eq!(category2_i18n_count, 40, "Expected 40 CATEGORY2_I18N records (20 Japanese + 20 English)");
    
    let category3_i18n_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM CATEGORY3_I18N WHERE USER_ID = ?")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(category3_i18n_count > 0, "No CATEGORY3_I18N records created");
    assert_eq!(category3_i18n_count, 252, "Expected 252 CATEGORY3_I18N records (126 Japanese + 126 English)");
    
    // Verify all English I18N records are present
    let category3_i18n_en: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM CATEGORY3_I18N WHERE USER_ID = ? AND LANG_CODE = 'en'")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(category3_i18n_en, 126, "Expected 126 English CATEGORY3_I18N records");
    
    // Verify it doesn't re-populate if called again
    let result2 = service.populate_default_categories(user_id).await;
    assert!(result2.is_ok());
    
    let category2_count_after: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_COUNT)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(category2_count, category2_count_after, "Categories should not be re-initialized");
}

#[tokio::test]
async fn test_get_category1_list() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    
    let user_id = 1;
    
    // Insert test data
    sqlx::query(
        "INSERT INTO CATEGORY1 (USER_ID, CATEGORY1_CODE, DISPLAY_ORDER, CATEGORY1_NAME, IS_DISABLED, ENTRY_DT) VALUES (?, ?, ?, ?, ?, datetime('now'))"
    )
    .bind(user_id)
    .bind("FOOD")
    .bind(1)
    .bind("Food")
    .bind(0)
    .execute(&pool)
    .await
    .unwrap();
    
    // Insert Japanese translation
    sqlx::query(
        "INSERT INTO CATEGORY1_I18N (USER_ID, CATEGORY1_CODE, LANG_CODE, CATEGORY1_NAME_I18N, ENTRY_DT) VALUES (?, ?, ?, ?, datetime('now'))"
    )
    .bind(user_id)
    .bind("FOOD")
    .bind("ja")
    .bind("食費")
    .execute(&pool)
    .await
    .unwrap();
    
    // Get with Japanese
    let categories_ja = service.get_category1_list(user_id, "ja").await.unwrap();
    assert_eq!(categories_ja.len(), 1);
    assert_eq!(categories_ja[0].category1_name, "食費");
    
    // Get with English (should fallback to default)
    let categories_en = service.get_category1_list(user_id, "en").await.unwrap();
    assert_eq!(categories_en.len(), 1);
    assert_eq!(categories_en[0].category1_name, "Food");
}

#[tokio::test]
async fn test_add_category2() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 1;
    
    // Setup: Create CATEGORY1
    setup_category1(&pool, user_id).await;
    
    // Add category2
    let result = service.add_category2(user_id, "EXPENSE", "食費", "Food").await;
    assert!(result.is_ok());
    let category2_code = result.unwrap();
    
    // Verify category2 was created
    let row = sqlx::query(sql_queries::TEST_CATEGORY_GET_CATEGORY2_NAME)
        .bind(user_id)
        .bind(&category2_code)
        .fetch_one(&pool)
        .await
        .unwrap();
    let name: String = row.get(0);
    assert_eq!(name, "Food");
    
    // Verify i18n records were created
    let ja_row = sqlx::query(sql_queries::TEST_CATEGORY_GET_CATEGORY2_I18N_NAME)
        .bind(user_id)
        .bind(&category2_code)
        .bind("ja")
        .fetch_one(&pool)
        .await
        .unwrap();
    let ja_name: String = ja_row.get(0);
    assert_eq!(ja_name, "食費");
}

#[tokio::test]
async fn test_add_category2_duplicate_name() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    
    // Add first category2
    service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    
    // Test 1: Try to add duplicate (same Japanese name)
    let result = service.add_category2(user_id, "EXPENSE", "食費", "Food2").await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), CategoryError::DuplicateName(_)));
    
    // Test 2: Try to add duplicate (same English name)
    let result2 = service.add_category2(user_id, "EXPENSE", "食費2", "Food").await;
    assert!(result2.is_err());
    assert!(matches!(result2.unwrap_err(), CategoryError::DuplicateName(_)));
    
    // Test 3: Try to add with Japanese name matching existing English name
    let result3 = service.add_category2(user_id, "EXPENSE", "Food", "Other").await;
    assert!(result3.is_err());
    assert!(matches!(result3.unwrap_err(), CategoryError::DuplicateName(_)));
    
    // Test 4: Try to add with English name matching existing Japanese name
    let result4 = service.add_category2(user_id, "EXPENSE", "Other", "食費").await;
    assert!(result4.is_err());
    assert!(matches!(result4.unwrap_err(), CategoryError::DuplicateName(_)));
}

#[tokio::test]
async fn test_add_category3() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    
    // Get the category2_code
    let category2_row = sqlx::query(sql_queries::TEST_CATEGORY_GET_FIRST_CATEGORY2_CODE)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let category2_code: String = category2_row.get(0);
    
    // Add category3
    let result = service.add_category3(user_id, "EXPENSE", &category2_code, "食料品", "Groceries").await;
    assert!(result.is_ok());
    let category3_code = result.unwrap();
    
    // Verify category3 was created
    let row = sqlx::query(sql_queries::TEST_CATEGORY_GET_CATEGORY3_NAME)
        .bind(user_id)
        .bind(&category3_code)
        .fetch_one(&pool)
        .await
        .unwrap();
    let name: String = row.get(0);
    assert_eq!(name, "Groceries");
}

#[tokio::test]
async fn test_add_category3_duplicate_name() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    
    let category2_row = sqlx::query(sql_queries::TEST_CATEGORY_GET_FIRST_CATEGORY2_CODE)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let category2_code: String = category2_row.get(0);
    
    // Add first category3
    service.add_category3(user_id, "EXPENSE", &category2_code, "食料品", "Groceries").await.unwrap();
    
    // Test 1: Try to add duplicate (same Japanese name)
    let result = service.add_category3(user_id, "EXPENSE", &category2_code, "食料品", "Groceries2").await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), CategoryError::DuplicateName(_)));
    
    // Test 2: Try to add duplicate (same English name)
    let result2 = service.add_category3(user_id, "EXPENSE", &category2_code, "食料品2", "Groceries").await;
    assert!(result2.is_err());
    assert!(matches!(result2.unwrap_err(), CategoryError::DuplicateName(_)));
    
    // Test 3: Try to add with Japanese name matching existing English name
    let result3 = service.add_category3(user_id, "EXPENSE", &category2_code, "Groceries", "Other").await;
    assert!(result3.is_err());
    assert!(matches!(result3.unwrap_err(), CategoryError::DuplicateName(_)));
    
    // Test 4: Try to add with English name matching existing Japanese name
    let result4 = service.add_category3(user_id, "EXPENSE", &category2_code, "Other", "食料品").await;
    assert!(result4.is_err());
    assert!(matches!(result4.unwrap_err(), CategoryError::DuplicateName(_)));
}

#[tokio::test]
async fn test_move_category2_order() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    
    // Setup CATEGORY1
    setup_category1(&pool, user_id).await;
    
    // Add three CATEGORY2 entries
    let category2_code1 = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    let category2_code2 = service.add_category2(user_id, "EXPENSE", "交通費", "Transportation").await.unwrap();
    let category2_code3 = service.add_category2(user_id, "EXPENSE", "娯楽費", "Entertainment").await.unwrap();
    
    // Get initial orders
    let order1: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let order2: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let order3: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code3)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // Verify initial order: category1 < category2 < category3
    assert!(order1 < order2);
    assert!(order2 < order3);
    
    // Move category2 up (swap with category1)
    service.move_category2_up(user_id, "EXPENSE", &category2_code2).await.unwrap();
    
    // Check new orders
    let new_order1: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let new_order2: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // category2 should now be before category1
    assert_eq!(new_order2, order1);
    assert_eq!(new_order1, order2);
    
    // Move category2 down (swap back with category1)
    service.move_category2_down(user_id, "EXPENSE", &category2_code2).await.unwrap();
    
    // Check orders are back to original
    let final_order1: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let final_order2: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    assert_eq!(final_order1, order1);
    assert_eq!(final_order2, order2);
}

#[tokio::test]
async fn test_move_category3_order() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    
    // Setup CATEGORY1 and CATEGORY2
    setup_category1(&pool, user_id).await;
    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    
    // Add three CATEGORY3 entries
    let category3_code1 = service.add_category3(user_id, "EXPENSE", &category2_code, "米", "Rice").await.unwrap();
    let category3_code2 = service.add_category3(user_id, "EXPENSE", &category2_code, "野菜", "Vegetables").await.unwrap();
    let _category3_code3 = service.add_category3(user_id, "EXPENSE", &category2_code, "肉", "Meat").await.unwrap();
    
    // Get initial orders
    let order1: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY3_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category3_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let order2: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY3_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category3_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // Verify initial order
    assert!(order1 < order2);
    
    // Move category3_code2 up
    service.move_category3_up(user_id, "EXPENSE", &category2_code, &category3_code2).await.unwrap();
    
    // Check new orders
    let new_order1: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY3_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category3_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let new_order2: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY3_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category3_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // category3_code2 should now be before category3_code1
    assert_eq!(new_order2, order1);
    assert_eq!(new_order1, order2);
    
    // Move category3_code2 down
    service.move_category3_down(user_id, "EXPENSE", &category2_code, &category3_code2).await.unwrap();
    
    // Check orders are back
    let final_order1: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY3_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category3_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let final_order2: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY3_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category3_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    assert_eq!(final_order1, order1);
    assert_eq!(final_order2, order2);
}

#[tokio::test]
async fn test_update_category2() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    
    // Update both names
    service.update_category2_i18n(user_id, "EXPENSE", &category2_code, "食費更新", "Food Updated")
        .await
        .unwrap();
    
    // Verify update
    let updated = service.get_category2_for_edit(user_id, "EXPENSE", &category2_code)
        .await
        .unwrap();
    
    assert_eq!(updated.name_ja, "食費更新");
    assert_eq!(updated.name_en, "Food Updated");
}

#[tokio::test]
async fn test_update_category3() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    let category3_code = service.add_category3(user_id, "EXPENSE", &category2_code, "米", "Rice").await.unwrap();
    
    // Update both names
    service.update_category3_i18n(user_id, "EXPENSE", &category2_code, &category3_code, "米更新", "Rice Updated")
        .await
        .unwrap();
    
    // Verify update
    let updated = service.get_category3_for_edit(user_id, "EXPENSE", &category2_code, &category3_code)
        .await
        .unwrap();
    
    assert_eq!(updated.name_ja, "米更新");
    assert_eq!(updated.name_en, "Rice Updated");
}

#[tokio::test]
async fn test_update_category2_duplicate_name() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    let _category2_code1 = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    let category2_code2 = service.add_category2(user_id, "EXPENSE", "交通費", "Transportation").await.unwrap();
    
    // Try to update category2_code2 with category2_code1's name (should fail)
    let result = service.update_category2_i18n(user_id, "EXPENSE", &category2_code2, "食費", "Food Updated").await;
    assert!(result.is_err());
    let error_message = result.unwrap_err().to_string();
    println!("Error message: {}", error_message);
    assert!(error_message.contains("Duplicate") || error_message.contains("duplicate") || error_message.contains("already exists"));
}

#[tokio::test]
async fn test_move_category2_boundary() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    let category2_code1 = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    let category2_code2 = service.add_category2(user_id, "EXPENSE", "交通費", "Transportation").await.unwrap();
    
    let order1_before: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // Try to move first item up (should be no-op)
    service.move_category2_up(user_id, "EXPENSE", &category2_code1).await.unwrap();
    
    let order1_after: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code1)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // Order should remain unchanged
    assert_eq!(order1_before, order1_after);
    
    let order2_before: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // Try to move last item down (should be no-op)
    service.move_category2_down(user_id, "EXPENSE", &category2_code2).await.unwrap();
    
    let order2_after: i64 = sqlx::query_scalar(sql_queries::TEST_CATEGORY2_GET_DISPLAY_ORDER)
        .bind(user_id)
        .bind(&category2_code2)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    // Order should remain unchanged
    assert_eq!(order2_before, order2_after);
}

#[tokio::test]
async fn test_get_category_for_edit() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    
    // Setup
    setup_category1(&pool, user_id).await;
    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();
    let category3_code = service.add_category3(user_id, "EXPENSE", &category2_code, "米", "Rice").await.unwrap();
    
    // Get category2 for edit
    let category2_edit = service.get_category2_for_edit(user_id, "EXPENSE", &category2_code)
        .await
        .unwrap();
    
    assert_eq!(category2_edit.code, category2_code);
    assert_eq!(category2_edit.name_ja, "食費");
    assert_eq!(category2_edit.name_en, "Food");
    
    // Get category3 for edit
    let category3_edit = service.get_category3_for_edit(user_id, "EXPENSE", &category2_code, &category3_code)
        .await
        .unwrap();
    
    assert_eq!(category3_edit.code, category3_code);
    assert_eq!(category3_edit.name_ja, "米");
    assert_eq!(category3_edit.name_en, "Rice");
}

// Fable-5 review #6 — a stale edit target (row removed from another
// window between list load and edit-modal open) must surface as
// `CategoryError::NotFound`, not as a raw sqlx `RowNotFound` string
// being displayed on screen through the generic error path.
#[tokio::test]
async fn test_get_category2_for_edit_returns_not_found_for_missing() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    setup_category1(&pool, user_id).await;

    let result = service.get_category2_for_edit(user_id, "EXPENSE", "NONEXISTENT").await;
    assert!(matches!(result.unwrap_err(), CategoryError::NotFound));
}

#[tokio::test]
async fn test_get_category3_for_edit_returns_not_found_for_missing() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    setup_category1(&pool, user_id).await;
    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();

    let result = service.get_category3_for_edit(user_id, "EXPENSE", &category2_code, "NONEXISTENT").await;
    assert!(matches!(result.unwrap_err(), CategoryError::NotFound));
}

// Fable-5 review #7 — logical delete of a category that is already gone
// (concurrent removal from another window) must return NotFound so the
// frontend shows the dedicated not_found toast, not a silent success.
#[tokio::test]
async fn test_disable_category2_returns_not_found_for_missing() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    setup_category1(&pool, user_id).await;

    let result = service.disable_category2(user_id, "EXPENSE", "NONEXISTENT").await;
    assert!(matches!(result.unwrap_err(), CategoryError::NotFound));
}

#[tokio::test]
async fn test_disable_category3_returns_not_found_for_missing() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    setup_category1(&pool, user_id).await;
    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();

    let result = service.disable_category3(user_id, "EXPENSE", &category2_code, "NONEXISTENT").await;
    assert!(matches!(result.unwrap_err(), CategoryError::NotFound));
}

// Fable-5 review #7 — the CATEGORY3 disable inside `disable_category2`
// sweeps children and may legitimately hit zero rows (leaf CATEGORY2);
// that must not be treated as NotFound as long as the CATEGORY2 itself
// is disabled successfully.
#[tokio::test]
async fn test_disable_category2_succeeds_with_no_children() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id: i64 = 1;
    setup_category1(&pool, user_id).await;
    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food").await.unwrap();

    let result = service.disable_category2(user_id, "EXPENSE", &category2_code).await;
    assert!(result.is_ok(), "leaf CATEGORY2 disable should succeed: {:?}", result.err());
}

// Issue #37 Phase 2-3 — bounded-field length checks must count
// characters (not bytes). CATEGORY*_I18N.*_NAME_I18N is VARCHAR(256).

#[tokio::test]
async fn test_add_category2_accepts_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 2;
    setup_category1(&pool, user_id).await;

    let result = service.add_category2(
        user_id,
        "EXPENSE",
        &"あ".repeat(consts::MAX_I18N_NAME_LEN),
        &"a".repeat(consts::MAX_I18N_NAME_LEN),
    ).await;
    assert!(result.is_ok(), "expected MAX_I18N_NAME_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_add_category2_rejects_over_max_chars_of_multibyte_ja_name() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 2;
    setup_category1(&pool, user_id).await;

    let result = service.add_category2(
        user_id,
        "EXPENSE",
        &"あ".repeat(consts::MAX_I18N_NAME_LEN + 1),
        "Food",
    ).await;
    let err = result.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_I18N_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

#[tokio::test]
async fn test_add_category2_rejects_over_max_chars_of_en_name() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 2;
    setup_category1(&pool, user_id).await;

    let result = service.add_category2(
        user_id,
        "EXPENSE",
        "食費",
        &"a".repeat(consts::MAX_I18N_NAME_LEN + 1),
    ).await;
    let err = result.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_I18N_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

#[tokio::test]
async fn test_add_category3_rejects_over_max_chars_of_multibyte_ja_name() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 2;
    setup_category1(&pool, user_id).await;

    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food")
        .await.unwrap();

    let result = service.add_category3(
        user_id,
        "EXPENSE",
        &category2_code,
        &"あ".repeat(consts::MAX_I18N_NAME_LEN + 1),
        "Rice",
    ).await;
    let err = result.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_I18N_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

#[tokio::test]
async fn test_update_category2_i18n_rejects_over_max_chars() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 2;
    setup_category1(&pool, user_id).await;

    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food")
        .await.unwrap();

    let result = service.update_category2_i18n(
        user_id,
        "EXPENSE",
        &category2_code,
        &"あ".repeat(consts::MAX_I18N_NAME_LEN + 1),
        "Food",
    ).await;
    let err = result.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_I18N_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

#[tokio::test]
async fn test_update_category3_i18n_rejects_over_max_chars() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 2;
    setup_category1(&pool, user_id).await;

    let category2_code = service.add_category2(user_id, "EXPENSE", "食費", "Food")
        .await.unwrap();
    let category3_code = service.add_category3(user_id, "EXPENSE", &category2_code, "米", "Rice")
        .await.unwrap();

    let result = service.update_category3_i18n(
        user_id,
        "EXPENSE",
        &category2_code,
        &category3_code,
        "米",
        &"a".repeat(consts::MAX_I18N_NAME_LEN + 1),
    ).await;
    let err = result.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_I18N_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

// ---- From<CategoryError> for ApiError -------------------------------
// These tests pin the wire codes that the frontend classifier
// (`res/js/master-crud.js::mapMasterErrorCode`) matches on. If a
// variant is renamed here or in api_error.rs, the JS side stops
// classifying its errors — hence the assertions on the stable
// `ApiError::CODE_*` constants.

#[test]
fn not_found_maps_to_not_found_code_with_category_entity() {
    let err: ApiError = CategoryError::NotFound.into();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("category"));
}

#[test]
fn duplicate_name_maps_to_duplicate_name_code_with_category_entity() {
    let err: ApiError = CategoryError::DuplicateName("食費".to_string()).into();
    assert_eq!(err.code, ApiError::CODE_DUPLICATE_NAME);
    assert_eq!(err.entity.as_deref(), Some("category"));
}

#[test]
fn validation_preserves_message_and_omits_entity() {
    let err: ApiError = CategoryError::Validation(
        "Japanese name must be 128 characters or less".to_string()
    ).into();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("128 characters"));
    assert!(err.entity.is_none());
}

#[test]
fn database_error_maps_to_database_code() {
    let err: ApiError = CategoryError::DatabaseError(sqlx::Error::RowNotFound).into();
    assert_eq!(err.code, ApiError::CODE_DATABASE);
    assert!(err.entity.is_none());
}

// PR11 (Fable-5 #31) — regression pins for the get_category_tree
// and get_category_tree_all refactor from 1+N+N×M queries to a
// 3-flat-queries + Rust HashMap grouping. Assert the JSON shape
// preserves the (category1 → category2 → category3) parent/child pairing and
// per-parent display order.

#[tokio::test]
async fn test_get_category_tree_groups_children_under_parent() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 1;
    setup_category1(&pool, user_id).await;

    // Two CATEGORY2 rows under EXPENSE, each with its own CATEGORY3
    // child. If the HashMap grouping ever confused parent scope, a
    // child would land on the wrong category2.
    let food = service
        .add_category2(user_id, "EXPENSE", "食費", "Food")
        .await
        .unwrap();
    let transport = service
        .add_category2(user_id, "EXPENSE", "交通費", "Transport")
        .await
        .unwrap();
    let rice = service
        .add_category3(user_id, "EXPENSE", &food, "米", "Rice")
        .await
        .unwrap();
    let train = service
        .add_category3(user_id, "EXPENSE", &transport, "電車", "Train")
        .await
        .unwrap();

    let tree = service.get_category_tree(user_id, "ja").await.unwrap();
    let root = tree.as_array().expect("tree root is a JSON array");
    // `setup_category1` seeds EXPENSE + INCOME + TRANSFER; we only
    // populated EXPENSE, so the other two exist with empty children.
    let expense = root
        .iter()
        .find(|n| n["category1"]["category1_code"] == "EXPENSE")
        .expect("EXPENSE category1 node missing");
    let category2 = expense["children"].as_array().expect("cat2 children array");
    assert_eq!(category2.len(), 2, "two category2 rows expected: {:?}", category2);

    let food_node = category2
        .iter()
        .find(|n| n["category2"]["category2_code"] == food.as_str())
        .expect("food category2 node missing");
    let food_children = food_node["children"].as_array().unwrap();
    assert_eq!(food_children.len(), 1, "food should have 1 category3");
    assert_eq!(food_children[0]["category3_code"], rice);

    let transport_node = category2
        .iter()
        .find(|n| n["category2"]["category2_code"] == transport.as_str())
        .expect("transport category2 node missing");
    let transport_children = transport_node["children"].as_array().unwrap();
    assert_eq!(transport_children.len(), 1, "transport should have 1 category3");
    assert_eq!(transport_children[0]["category3_code"], train);
}

#[tokio::test]
async fn test_get_category_tree_preserves_display_order() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 1;
    setup_category1(&pool, user_id).await;

    // Add three CATEGORY2 rows; they get DISPLAY_ORDER 1, 2, 3.
    let a = service.add_category2(user_id, "EXPENSE", "A_ja", "A").await.unwrap();
    let b = service.add_category2(user_id, "EXPENSE", "B_ja", "B").await.unwrap();
    let c = service.add_category2(user_id, "EXPENSE", "C_ja", "C").await.unwrap();

    // Move B up so the display order becomes: B, A, C (1, 2, 3).
    service.move_category2_up(user_id, "EXPENSE", &b).await.unwrap();

    let tree = service.get_category_tree(user_id, "ja").await.unwrap();
    let expense = tree.as_array().unwrap()
        .iter()
        .find(|n| n["category1"]["category1_code"] == "EXPENSE")
        .unwrap();
    let category2 = expense["children"].as_array().unwrap();
    let order: Vec<&str> = category2
        .iter()
        .map(|n| n["category2"]["category2_code"].as_str().unwrap())
        .collect();
    assert_eq!(order, vec![b.as_str(), a.as_str(), c.as_str()],
               "display order must survive the flat-query grouping");
}

#[tokio::test]
async fn test_get_category_tree_all_includes_disabled_flags() {
    let pool = setup_test_db().await;
    let service = CategoryService::new(pool.clone());
    let user_id = 1;
    setup_category1(&pool, user_id).await;

    let food = service
        .add_category2(user_id, "EXPENSE", "食費", "Food")
        .await
        .unwrap();
    let rice = service
        .add_category3(user_id, "EXPENSE", &food, "米", "Rice")
        .await
        .unwrap();

    // Disable both to confirm `_all` shows them.
    service.disable_category3(user_id, "EXPENSE", &food, &rice).await.unwrap();
    service.disable_category2(user_id, "EXPENSE", &food).await.unwrap();

    let tree_all = service.get_category_tree_all(user_id, "ja").await.unwrap();
    let expense_all = tree_all.as_array().unwrap()
        .iter()
        .find(|n| n["category1"]["category1_code"] == "EXPENSE")
        .unwrap();
    let category2 = expense_all["children"].as_array().unwrap();
    let food_node = category2
        .iter()
        .find(|n| n["category2"]["category2_code"] == food.as_str())
        .expect("disabled category2 must still appear in _all");
    assert_eq!(
        food_node["category2"]["is_disabled"].as_i64(),
        Some(1),
        "disabled category2 must carry is_disabled=1 in _all"
    );
    let category3_children = food_node["children"].as_array().unwrap();
    assert_eq!(category3_children.len(), 1);
    assert_eq!(
        category3_children[0]["is_disabled"].as_i64(),
        Some(1),
        "disabled category3 must carry is_disabled=1 in _all"
    );

    // Sanity: the visible-only tree filters them out.
    let visible = service.get_category_tree(user_id, "ja").await.unwrap();
    let visible_expense = visible.as_array().unwrap()
        .iter()
        .find(|n| n["category1"]["category1_code"] == "EXPENSE")
        .unwrap();
    let visible_category2 = visible_expense["children"].as_array().unwrap();
    assert!(
        !visible_category2.iter().any(|n| n["category2"]["category2_code"] == food.as_str()),
        "disabled category2 must NOT appear in get_category_tree"
    );
}

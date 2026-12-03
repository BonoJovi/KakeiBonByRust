use super::*;
use crate::consts;
use crate::test_helpers::database::{setup_test_db, create_test_admin};

#[tokio::test]
async fn test_register_general_user() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;
    
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password123")
        .await
        .unwrap();
    
    assert!(user_id > 1);
    
    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "testuser");
    assert_eq!(user.role, ROLE_USER);
}

#[tokio::test]
async fn test_update_general_user() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password_123456789")
        .await
        .unwrap();

    service.update_general_user(user_id, Some("newname"))
        .await
        .unwrap();

    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "newname");

    service.update_general_user_with_password(
        user_id,
        "password_123456789",
        None,
        Some("new_password_123456"),
    ).await.unwrap();

    let user = service.get_user(user_id).await.unwrap();
    assert!(user.update_dt.is_some());
}

#[tokio::test]
async fn test_update_general_user_username_only() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password_123456789")
        .await
        .unwrap();

    // Update username only, password remains unchanged
    service.update_general_user(user_id, Some("updateduser"))
        .await
        .unwrap();

    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "updateduser");
    assert_eq!(user.role, ROLE_USER);
    assert!(user.update_dt.is_some());
}

#[tokio::test]
async fn test_update_general_user_password_only() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password_123456789")
        .await
        .unwrap();

    // Update password only, username remains unchanged
    service.update_general_user_with_password(
        user_id,
        "password_123456789",
        None,
        Some("new_password_123456"),
    ).await.unwrap();

    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "testuser");
    assert_eq!(user.role, ROLE_USER);
    assert!(user.update_dt.is_some());

    // Verify new password works
    let row = sqlx::query(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let password_hash: String = row.get(0);
    assert!(verify_password("new_password_123456", &password_hash).unwrap());
}

#[tokio::test]
async fn test_update_general_user_username_and_password() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password_123456789")
        .await
        .unwrap();

    // Update both username and password in one atomic call.
    service.update_general_user_with_password(
        user_id,
        "password_123456789",
        Some("superuser"),
        Some("super_password_123456"),
    ).await.unwrap();

    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "superuser");
    assert_eq!(user.role, ROLE_USER);
    assert!(user.update_dt.is_some());

    // Verify new password works
    let row = sqlx::query(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let password_hash: String = row.get(0);
    assert!(verify_password("super_password_123456", &password_hash).unwrap());
}

#[tokio::test]
async fn test_update_admin_user() {
    let pool = setup_test_db().await;
    let admin_id = create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());

    service.update_admin_user(admin_id, Some("superadmin"))
        .await
        .unwrap();

    let user = service.get_user(admin_id).await.unwrap();
    assert_eq!(user.name, "superadmin");
    assert_eq!(user.role, ROLE_ADMIN);
}

#[tokio::test]
async fn test_update_admin_user_username_only() {
    let pool = setup_test_db().await;
    let admin_id = create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());

    // Update username only, password remains unchanged
    service.update_admin_user(admin_id, Some("newadmin"))
        .await
        .unwrap();

    let user = service.get_user(admin_id).await.unwrap();
    assert_eq!(user.name, "newadmin");
    assert_eq!(user.role, ROLE_ADMIN);
    assert!(user.update_dt.is_some());
}

#[tokio::test]
async fn test_update_admin_user_password_only() {
    let pool = setup_test_db().await;
    let admin_id = create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());

    // Update password only, username remains unchanged
    service.update_admin_user_with_password(
        admin_id,
        "admin_password123456",
        None,
        Some("new_password_123456"),
    ).await.unwrap();

    let user = service.get_user(admin_id).await.unwrap();
    assert_eq!(user.name, "admin");
    assert_eq!(user.role, ROLE_ADMIN);
    assert!(user.update_dt.is_some());

    // Verify new password works
    let row = sqlx::query(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(admin_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let password_hash: String = row.get(0);
    assert!(verify_password("new_password_123456", &password_hash).unwrap());
}

#[tokio::test]
async fn test_update_admin_user_username_and_password() {
    let pool = setup_test_db().await;
    let admin_id = create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());

    // Update both username and password
    service.update_admin_user_with_password(
        admin_id,
        "admin_password123456",
        Some("superadmin"),
        Some("super_password_123456"),
    ).await.unwrap();

    let user = service.get_user(admin_id).await.unwrap();
    assert_eq!(user.name, "superadmin");
    assert_eq!(user.role, ROLE_ADMIN);
    assert!(user.update_dt.is_some());

    // Verify new password works
    let row = sqlx::query(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(admin_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let password_hash: String = row.get(0);
    assert!(verify_password("super_password_123456", &password_hash).unwrap());
}

#[tokio::test]
async fn test_delete_general_user() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;
    
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password123")
        .await
        .unwrap();
    // The last general user cannot be deleted (scan2-C5), so keep another.
    service.register_general_user("otheruser", "password123")
        .await
        .unwrap();
    
    service.delete_general_user(user_id).await.unwrap();
    
    let result = service.get_user(user_id).await;
    assert!(matches!(result, Err(UserManagementError::UserNotFound)));
}

#[tokio::test]
async fn test_cannot_delete_admin_user() {
    let pool = setup_test_db().await;
    let admin_id = create_test_admin(&pool, "admin", "admin_password123456").await;
    
    let service = UserManagementService::new(pool.clone());
    
    let result = service.delete_general_user(admin_id).await;
    assert!(matches!(result, Err(UserManagementError::AdminUserCannotBeDeleted)));
}

#[tokio::test]
async fn test_duplicate_username() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;
    
    let service = UserManagementService::new(pool.clone());
    service.register_general_user("testuser", "password123")
        .await
        .unwrap();
    
    let result = service.register_general_user("testuser", "password456").await;
    assert!(matches!(result, Err(UserManagementError::DuplicateUsername)));
}

#[tokio::test]
async fn test_list_users() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    service.register_general_user("user1", "password1").await.unwrap();
    service.register_general_user("user2", "password2").await.unwrap();

    let users = service.list_users().await.unwrap();
    assert_eq!(users.len(), 3);
}

// Issue #37 Phase 2-3 — bounded-field length checks must count
// characters (not bytes). Japanese is 3 bytes per char in UTF-8.

#[tokio::test]
async fn test_register_general_user_accepts_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let name = "あ".repeat(consts::MAX_NAME_LEN);
    let result = service.register_general_user(&name, "password123456").await;
    assert!(result.is_ok(), "expected MAX_NAME_LEN multibyte chars to be accepted: {:?}", result.err());
}

#[tokio::test]
async fn test_register_general_user_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let name = "あ".repeat(consts::MAX_NAME_LEN + 1);
    let err = service.register_general_user(&name, "password123456").await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", msg);
}

/// Fable-5 review #1/#5 — a password change with the wrong "current
/// password" must be rejected with `OldPasswordIncorrect` before any
/// state changes. The password hash and update timestamp must remain
/// untouched so the caller can retry, and so a mistyped current
/// password can never advance the rest of the flow (which would
/// leave `re_encrypt_user_data_in_tx` computing a new key from
/// garbage input, then stamping the correct new hash next to
/// stranded ciphertext).
#[tokio::test]
async fn test_update_general_user_with_password_rejects_wrong_old_password() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password_123456789")
        .await
        .unwrap();

    // Snapshot the pre-change hash so we can assert it did not move.
    let before: String = sqlx::query_scalar(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let err = service.update_general_user_with_password(
        user_id,
        "wrong_old_password!!",
        Some("would-not-take"),
        Some("would_not_take_1234"),
    ).await.unwrap_err();
    assert!(matches!(err, UserManagementError::OldPasswordIncorrect));

    // Hash unchanged — the rejected attempt did not partially commit.
    let after: String = sqlx::query_scalar(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(before, after);

    // Username unchanged — the rename bundled with the password
    // change did not sneak through either.
    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "testuser");
}

/// CodeRabbit review on #123 — the rename-only branch of
/// `update_general_user_with_password` (`new_password: None`) used
/// to return `SecurityError::InvalidPassword`, which mapped to
/// `ApiError::validation` instead of `old_password_incorrect`. The
/// frontend then dropped through to the generic "save failed"
/// message even though the same input at the password-change
/// branch would have highlighted the current-password field. This
/// pin locks the two branches to the same error code.
#[tokio::test]
async fn test_update_general_user_with_password_rename_only_rejects_wrong_old_password() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password_123456789")
        .await
        .unwrap();

    // new_password = None → rename-only branch; wrong old_password
    // must still classify as OldPasswordIncorrect.
    let err = service.update_general_user_with_password(
        user_id,
        "wrong_old_password!!",
        Some("would-not-take"),
        None,
    ).await.unwrap_err();
    assert!(matches!(err, UserManagementError::OldPasswordIncorrect));

    // Username unchanged — the rename did not partially commit.
    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "testuser");
}

/// Admin-side counterpart to
/// [`test_update_general_user_with_password_rejects_wrong_old_password`].
#[tokio::test]
async fn test_update_admin_user_with_password_rejects_wrong_old_password() {
    let pool = setup_test_db().await;
    let admin_id = create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());

    let before: String = sqlx::query_scalar(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(admin_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let err = service.update_admin_user_with_password(
        admin_id,
        "wrong_admin_password!",
        None,
        Some("would_not_take_1234"),
    ).await.unwrap_err();
    assert!(matches!(err, UserManagementError::OldPasswordIncorrect));

    let after: String = sqlx::query_scalar(sql_queries::TEST_USER_GET_PASSWORD_BY_ID)
        .bind(admin_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(before, after);
}

#[tokio::test]
async fn test_update_general_user_rejects_over_max_chars_of_multibyte_name() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", "admin_password123456").await;

    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("testuser", "password123456")
        .await.unwrap();

    let name = "あ".repeat(consts::MAX_NAME_LEN + 1);
    let err = service.update_general_user(user_id, Some(&name)).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", msg);
}

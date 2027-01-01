use super::*;
use crate::consts;
use crate::services::key_store;
use crate::test_helpers::database::{setup_test_db, create_test_admin, register_test_admin};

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
    let admin_id = register_test_admin(&pool, "admin", "admin_password123456").await;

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
    let admin_id = register_test_admin(&pool, "admin", "admin_password123456").await;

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
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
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
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

// ---------------------------------------------------------------------------
// Latent-audit L23: an administrator sets a new password for a general user
// who forgot theirs. The old password is not needed, so encrypted values
// (keyed by the old password) cannot be re-encrypted: a user with such
// values is refused.
// ---------------------------------------------------------------------------

async fn stored_password_hash(pool: &SqlitePool, user_id: i64) -> String {
    let row = sqlx::query(sql_queries::USER_GET_PASSWORD_BY_ID)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap();
    row.get(0)
}

/// A table with an encrypted column, registered before any value is in it.
async fn register_encrypted_test_column(pool: &SqlitePool) {
    sqlx::query("CREATE TABLE L23_SECRETS (USER_ID INTEGER NOT NULL, SECRET_NOTE TEXT)")
        .execute(pool)
        .await
        .unwrap();
    crate::services::encryption::EncryptionService::new(pool.clone())
        .register_encrypted_field("L23_SECRETS", "SECRET_NOTE", None)
        .await
        .unwrap();
}

/// The administrator as the reset command sees them: the session user and
/// the secret key opened at login.
async fn test_admin_session(
    pool: &SqlitePool,
) -> (crate::types::session::User, zeroize::Zeroizing<[u8; crate::consts::ADMIN_KEY_LEN]>) {
    let admin_id = create_test_admin(pool, "admin", "admin_password123456").await;
    let secret = crate::user_database::open_admin_secret_key(pool, admin_id, "admin_password123456")
        .await
        .unwrap()
        .unwrap();
    (crate::types::session::User { user_id: admin_id, name: "admin".to_string(), role: ROLE_ADMIN }, secret)
}

#[tokio::test]
async fn should_set_the_new_password_when_an_administrator_resets_a_general_user() {
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("forgetful", "old_password_123456").await.unwrap();

    service.reset_general_user_password(&admin, &admin_secret, user_id, "new_password_123456", None).await.unwrap();

    let hash = stored_password_hash(&pool, user_id).await;
    assert!(verify_password("new_password_123456", &hash).unwrap());
    assert!(!verify_password("old_password_123456", &hash).unwrap());
    let user = service.get_user(user_id).await.unwrap();
    assert_eq!(user.name, "forgetful");
    assert!(user.update_dt.is_some());
}

#[tokio::test]
async fn should_rename_and_set_the_password_together_when_a_new_username_is_given() {
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("forgetful", "old_password_123456").await.unwrap();

    service
        .reset_general_user_password(&admin, &admin_secret, user_id, "new_password_123456", Some("renamed"))
        .await
        .unwrap();

    assert_eq!(service.get_user(user_id).await.unwrap().name, "renamed");
    assert!(verify_password("new_password_123456", &stored_password_hash(&pool, user_id).await).unwrap());
}

#[tokio::test]
async fn should_keep_the_old_password_when_the_new_username_is_taken() {
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("forgetful", "old_password_123456").await.unwrap();
    service.register_general_user("other", "other_password_1234").await.unwrap();

    let result = service
        .reset_general_user_password(&admin, &admin_secret, user_id, "new_password_123456", Some("other"))
        .await;

    assert!(matches!(result, Err(UserManagementError::DuplicateUsername)), "{result:?}");
    assert!(verify_password("old_password_123456", &stored_password_hash(&pool, user_id).await).unwrap());
}

#[tokio::test]
async fn should_refuse_when_the_target_is_the_administrator() {
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let admin_id = admin.user_id;
    let service = UserManagementService::new(pool.clone());

    let result = service.reset_general_user_password(&admin, &admin_secret, admin_id, "new_password_123456", None).await;

    assert!(matches!(result, Err(UserManagementError::InvalidRole)), "{result:?}");
    assert!(verify_password("admin_password123456", &stored_password_hash(&pool, admin_id).await).unwrap());
}

#[tokio::test]
async fn should_record_the_reset_and_keep_the_data_openable_when_an_administrator_resets() {
    // The user's data no longer has to be re-encrypted (it used to be
    // refused when the user had encrypted values): the database key is
    // opened from the administrator's sealed copy and wrapped again.
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("forgetful", "old_password_123456").await.unwrap();

    service.reset_general_user_password(&admin, &admin_secret, user_id, "new_password_123456", None).await.unwrap();

    let user_database = crate::user_database::open_user_database(
        &pool, service.user_db_dir(), user_id, "new_password_123456",
    ).await.expect("the new password opens the user's database");
    user_database.close().await;
    let stored = key_store::get_user_database_key(&pool, user_id).await.unwrap().unwrap();
    assert!(stored.password_reset_dt.is_some(), "the user is told at the next login");
    let log = service.list_password_reset_log().await.unwrap();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].admin_name, "admin");
    assert_eq!(log[0].target_name, "forgetful");
}

#[tokio::test]
async fn should_record_the_current_admin_name_when_the_admin_renamed_after_login() {
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("forgetful", "old_password_123456").await.unwrap();
    service.update_admin_user(admin.user_id, Some("renamed")).await.unwrap();

    service.reset_general_user_password(&admin, &admin_secret, user_id, "new_password_123456", None).await.unwrap();

    let log = service.list_password_reset_log().await.unwrap();
    assert_eq!(log[0].admin_name, "renamed");
}

#[tokio::test]
async fn should_keep_the_reset_notice_when_the_user_saves_the_same_password() {
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("forgetful", "old_password_123456").await.unwrap();
    service.reset_general_user_password(&admin, &admin_secret, user_id, "new_password_123456", None).await.unwrap();

    service
        .update_general_user_with_password(user_id, "new_password_123456", None, Some("new_password_123456"))
        .await
        .unwrap();

    let stored = key_store::get_user_database_key(&pool, user_id).await.unwrap().unwrap();
    assert!(stored.password_reset_dt.is_some());
}

#[tokio::test]
async fn should_set_admin_password_when_recovery_code_is_right() {
    let pool = setup_test_db().await;
    let auth = crate::services::auth::AuthService::new(pool.clone());
    let recovery_code = auth.register_admin_user("admin", "admin_password123456").await.unwrap();
    let service = UserManagementService::new(pool.clone());
    let admin_id = key_store::get_admin_keys(&pool).await.unwrap().unwrap().user_id;

    let wrong = service.reset_admin_password_with_recovery_code("admin", "AAAA-BBBB-CCCC-DDDD-EEEE-FFFF", "new_password_123456").await;
    assert!(matches!(wrong, Err(UserManagementError::RecoveryCodeIncorrect)), "{wrong:?}");
    let not_admin = service.reset_admin_password_with_recovery_code("nobody", &recovery_code, "new_password_123456").await;
    assert!(matches!(not_admin, Err(UserManagementError::RecoveryCodeIncorrect)), "{not_admin:?}");

    service
        .reset_admin_password_with_recovery_code(" admin ", &recovery_code.to_lowercase(), "new_password_123456")
        .await
        .unwrap();

    assert!(verify_password("new_password_123456", &stored_password_hash(&pool, admin_id).await).unwrap());
    let user_database = crate::user_database::open_user_database(
        &pool, auth.user_db_dir(), admin_id, "new_password_123456",
    ).await.expect("the new password opens the administrator's database");
    user_database.close().await;
    let secret = crate::user_database::open_admin_secret_key(&pool, admin_id, "new_password_123456").await.unwrap();
    assert!(secret.is_some(), "the new password opens the administrator's secret key");
    assert_eq!(service.list_password_reset_log().await.unwrap().len(), 1);
}

#[tokio::test]
async fn should_reset_when_an_encrypted_column_exists_but_the_user_has_no_value_in_it() {
    let pool = setup_test_db().await;
    let (admin, admin_secret) = test_admin_session(&pool).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("forgetful", "old_password_123456").await.unwrap();
    let other_id = service.register_general_user("other", "other_password_1234").await.unwrap();
    register_encrypted_test_column(&pool).await;
    // A NULL value of this user and a value of another user do not count.
    sqlx::query("INSERT INTO L23_SECRETS (USER_ID, SECRET_NOTE) VALUES (?, NULL), (?, 'ciphertext')")
        .bind(user_id)
        .bind(other_id)
        .execute(&pool)
        .await
        .unwrap();

    service.reset_general_user_password(&admin, &admin_secret, user_id, "new_password_123456", None).await.unwrap();

    assert!(verify_password("new_password_123456", &stored_password_hash(&pool, user_id).await).unwrap());
}

#[test]
fn should_map_encrypted_data_present_to_its_own_api_code_when_converted() {
    let err: ApiError = UserManagementError::EncryptedDataPresent.into();
    assert_eq!(err.code, ApiError::CODE_PASSWORD_RESET_ENCRYPTED_DATA);
    assert_eq!(err.code, "password_reset_encrypted_data");
}

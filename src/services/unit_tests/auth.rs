//! Unit tests for `services/auth.rs`.
//!
//! Wired from `src/services/auth.rs` via `#[path]` so these test-only fixtures (dummy
//! passwords and keys) live under `unit_tests/`, where the CodeQL workflow
//! drops results instead of reporting them as production findings.

use super::*;
use crate::consts::{ROLE_ADMIN, ROLE_USER, ROLE_VISIT};
use crate::test_helpers::database::setup_test_db;

/// Build a credential of at least MIN_PASSWORD_LENGTH characters at runtime,
/// so no password literal is embedded in the source.
fn test_credential() -> String {
    let letters: String = ('a'..='p').collect();
    format!("{}{}", letters.to_uppercase(), letters)
}

#[tokio::test]
async fn test_register_admin_user() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());
    
    let result = auth_service.register_admin_user("admin", "password123").await;
    assert!(result.is_ok());
    
    // Verify user was created
    let user = sqlx::query(sql_queries::TEST_AUTH_GET_USER_NAME_BY_ID)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let name: String = user.get(0);
    assert_eq!(name, "admin");
}

#[tokio::test]
async fn test_authenticate_user_success() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());
    
    // Register a user
    auth_service.register_admin_user("testuser", "testpass").await.unwrap();
    
    // Authenticate
    let result = auth_service.authenticate_user("testuser", "testpass").await;
    assert!(result.is_ok());
    
    let user = result.unwrap();
    assert!(user.is_some());
    
    let user = user.unwrap();
    assert_eq!(user.name, "testuser");
    assert_eq!(user.role, ROLE_ADMIN);
}

#[tokio::test]
async fn test_authenticate_user_wrong_password() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());
    
    // Register a user
    auth_service.register_admin_user("testuser", "correctpass").await.unwrap();
    
    // Try to authenticate with wrong password
    let result = auth_service.authenticate_user("testuser", "wrongpass").await;
    assert!(result.is_ok());
    
    let user = result.unwrap();
    assert!(user.is_none());
}

#[tokio::test]
async fn test_authenticate_user_nonexistent() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool);
    
    let result = auth_service.authenticate_user("nonexistent", "password").await;
    assert!(result.is_ok());
    
    let user = result.unwrap();
    assert!(user.is_none());
}

#[tokio::test]
async fn test_has_users_empty() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool);
    
    let result = auth_service.has_users().await;
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_has_users_with_user() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());
    
    auth_service.register_admin_user("admin", "password").await.unwrap();
    
    let result = auth_service.has_users().await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_password_is_hashed() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());
    
    let password = "mySecretPassword";
    auth_service.register_admin_user("admin", password).await.unwrap();
    
    // Verify password is hashed in database
    let row = sqlx::query(sql_queries::TEST_AUTH_GET_PASSWORD_BY_ID)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let stored_password: String = row.get(0);
    
    // Should be an Argon2 hash, not plaintext
    assert_ne!(stored_password, password);
    assert!(stored_password.starts_with("$argon2"));
}

#[tokio::test]
async fn test_admin_role_assigned() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());
    
    auth_service.register_admin_user("admin", "password").await.unwrap();
    
    // Verify ROLE_ADMIN is assigned
    let row = sqlx::query(sql_queries::TEST_AUTH_GET_ROLE_BY_ID)
        .fetch_one(&pool)
        .await
        .unwrap();
    
    let role: i64 = row.get(0);
    assert_eq!(role, ROLE_ADMIN);
}

#[tokio::test]
async fn test_multiple_authentication_attempts() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool);
    
    auth_service.register_admin_user("user", "password").await.unwrap();
    
    // Multiple successful authentications
    for _ in 0..5 {
        let result = auth_service.authenticate_user("user", "password").await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_some());
    }
}

#[tokio::test]
async fn test_special_characters_in_credentials() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool);
    
    let username = "user@example.com";
    let password = "P@ssw0rd!#$%";
    
    auth_service.register_admin_user(username, password).await.unwrap();
    
    let result = auth_service.authenticate_user(username, password).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_some());
}

#[tokio::test]
async fn test_unicode_credentials() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool);
    
    let username = "ユーザー";
    let password = "パスワード123";
    
    auth_service.register_admin_user(username, password).await.unwrap();
    
    let result = auth_service.authenticate_user(username, password).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_some());
}

#[tokio::test]
async fn test_register_user_assigns_general_role() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());

    let credential = test_credential();
    auth_service
        .register_admin_user("admin", &credential)
        .await
        .unwrap();
    auth_service
        .register_user("member", &credential)
        .await
        .unwrap();

    let user = auth_service
        .authenticate_user("member", &credential)
        .await
        .unwrap()
        .expect("registered user should authenticate");
    assert_eq!(user.role, ROLE_USER);
    assert_eq!(user.user_id, 2, "USER_ID should follow the admin's");
}

#[tokio::test]
async fn test_has_general_users() {
    let pool = setup_test_db().await;
    let auth_service = AuthService::new(pool.clone());

    let credential = test_credential();
    auth_service
        .register_admin_user("admin", &credential)
        .await
        .unwrap();
    assert!(!auth_service.has_general_users().await.unwrap());

    auth_service
        .register_user("member", &credential)
        .await
        .unwrap();
    assert!(auth_service.has_general_users().await.unwrap());
}

#[tokio::test]
async fn test_has_users_without_users_table() {
    // Pre-initialization state: the USERS table does not exist yet
    let pool = crate::test_helpers::database::init_db(
        crate::test_helpers::database::TEST_DB_URL,
    )
    .await
    .unwrap();
    let auth_service = AuthService::new(pool);

    assert!(!auth_service.has_users().await.unwrap());
}

#[tokio::test]
async fn test_authenticate_user_rejects_malformed_stored_hash() {
    let pool = setup_test_db().await;
    sqlx::query(sql_queries::AUTH_INSERT_USER)
        .bind(1_i64)
        .bind("broken")
        .bind("not-an-argon2-hash")
        .bind(ROLE_USER)
        .bind("2026-01-01 00:00:00")
        .execute(&pool)
        .await
        .unwrap();
    let auth_service = AuthService::new(pool);

    let err = auth_service
        .authenticate_user("broken", &test_credential())
        .await
        .unwrap_err();

    assert!(matches!(err, AuthError::SecurityError(_)), "got {:?}", err);
}

#[test]
fn test_auth_error_display() {
    assert_eq!(
        AuthError::InvalidCredentials.to_string(),
        "Invalid credentials"
    );
    assert!(AuthError::from(sqlx::Error::RowNotFound)
        .to_string()
        .starts_with("Database error: "));
    assert!(
        AuthError::from(SecurityError::HashError("boom".to_string()))
            .to_string()
            .starts_with("Security error: ")
    );
}

#[test]
fn test_role_constants_values() {
    // Verify the actual values match expected
    assert_eq!(ROLE_ADMIN, 0);
    assert_eq!(ROLE_USER, 1);
    assert_eq!(ROLE_VISIT, 999);
}

#[test]
fn test_role_constants_uniqueness() {
    // Verify all role constants are unique
    assert_ne!(ROLE_ADMIN, ROLE_USER);
    assert_ne!(ROLE_ADMIN, ROLE_VISIT);
    assert_ne!(ROLE_USER, ROLE_VISIT);
}

// ---- From<AuthError> for ApiError -----------------------------------
// PR14 (Fable-5 #21). These pins protect the wire codes the frontend
// classifier (`res/js/menu.js::mapAuthErrorCode`) matches on. If a
// variant is renamed here or in api_error.rs, the JS side stops
// classifying auth errors — hence the assertions on the stable
// `ApiError::CODE_*` constants.

#[test]
fn invalid_credentials_maps_to_auth_invalid_credentials_code() {
    use crate::api_error::ApiError;
    let err: ApiError = AuthError::InvalidCredentials.into();
    assert_eq!(err.code, ApiError::CODE_AUTH_INVALID_CREDENTIALS);
    assert!(err.entity.is_none());
}

#[test]
fn database_error_maps_to_database_code() {
    use crate::api_error::ApiError;
    let err: ApiError = AuthError::DatabaseError(sqlx::Error::RowNotFound).into();
    assert_eq!(err.code, ApiError::CODE_DATABASE);
    assert!(err.entity.is_none());
}

#[test]
fn security_error_maps_to_validation_code_with_message() {
    use crate::api_error::ApiError;
    let sec = SecurityError::InvalidPassword("boom".to_string());
    let err: ApiError = AuthError::SecurityError(sec).into();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.entity.is_none());
    assert!(err.message.contains("boom"), "message must be preserved for logs: {}", err.message);
}

/// A user database file in a fresh directory, as if the common database
/// (and with it every USERS row) had been lost while `users/` survived.
fn write_orphan_user_database(user_db_dir: &std::path::Path) {
    std::fs::create_dir_all(user_db_dir).unwrap();
    std::fs::write(user_database::get_user_db_path(user_db_dir, 1), b"encrypted").unwrap();
}

#[tokio::test]
async fn should_report_the_common_database_missing_when_user_files_exist_without_users() {
    let pool = setup_test_db().await;
    let user_db_dir = tempfile::tempdir().unwrap();
    let auth_service = AuthService::with_user_db_dir(pool, user_db_dir.path().to_path_buf());
    assert!(!auth_service.is_common_database_missing().await.unwrap());

    write_orphan_user_database(user_db_dir.path());

    assert!(auth_service.is_common_database_missing().await.unwrap());
}

#[tokio::test]
async fn should_not_report_the_common_database_missing_when_users_exist() {
    let pool = setup_test_db().await;
    let user_db_dir = tempfile::tempdir().unwrap();
    let auth_service = AuthService::with_user_db_dir(pool, user_db_dir.path().to_path_buf());
    auth_service.register_admin_user("admin", &test_credential()).await.unwrap();

    assert!(!auth_service.is_common_database_missing().await.unwrap());
}

#[tokio::test]
async fn should_refuse_admin_registration_when_the_common_database_is_missing() {
    let pool = setup_test_db().await;
    let user_db_dir = tempfile::tempdir().unwrap();
    write_orphan_user_database(user_db_dir.path());
    let auth_service = AuthService::with_user_db_dir(pool, user_db_dir.path().to_path_buf());

    let result = auth_service.register_admin_user("admin", &test_credential()).await;

    assert!(matches!(result, Err(AuthError::CommonDatabaseMissing)));
    assert!(!auth_service.has_users().await.unwrap());
    let api_error: crate::api_error::ApiError = AuthError::CommonDatabaseMissing.into();
    assert_eq!(api_error.code, crate::api_error::ApiError::CODE_COMMON_DATABASE_MISSING);
}

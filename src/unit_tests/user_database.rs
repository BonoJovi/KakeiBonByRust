use super::*;
use crate::database_key::DatabaseKeyError;
use crate::services::auth::AuthService;
use crate::services::user_management::UserManagementService;
use crate::sql_queries;
use crate::test_helpers::database::{create_test_admin, setup_test_db};

const TEST_ADMIN_PASSWORD: &str = "admin_password_1234567";
const TEST_USER_PASSWORD: &str = "user_password_12345678";
const TEST_WRONG_PASSWORD: &str = "wrong_password_12345678";

async fn count_categories(pool: &SqlitePool, user_id: i64) -> i64 {
    sqlx::query_scalar(sql_queries::TEST_COUNT_CATEGORY1_BY_USER)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .expect("count categories")
}

#[tokio::test]
async fn should_open_own_database_when_password_is_right() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", TEST_ADMIN_PASSWORD).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");

    let user_database = open_user_database(&pool, service.user_db_dir(), user_id, TEST_USER_PASSWORD)
        .await
        .expect("open");
    assert_eq!(user_database.user_id(), user_id);
    assert!(count_categories(user_database.pool(), user_id).await > 0);
    user_database.close().await;
}

#[tokio::test]
async fn should_refuse_to_open_when_password_is_wrong() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", TEST_ADMIN_PASSWORD).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");

    let result = open_user_database(&pool, service.user_db_dir(), user_id, TEST_WRONG_PASSWORD).await;
    assert!(matches!(result, Err(UserDatabaseError::Key(DatabaseKeyError::WrongSecret))));
}

#[tokio::test]
async fn should_keep_household_data_out_of_common_database_when_user_is_registered() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", TEST_ADMIN_PASSWORD).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");

    assert_eq!(count_categories(&pool, user_id).await, 0);
    let path = get_user_db_path(service.user_db_dir(), user_id);
    let bytes = std::fs::read(&path).expect("read user database");
    assert!(!bytes.starts_with(b"SQLite format 3"), "the user database must be encrypted");
}

#[tokio::test]
async fn should_refuse_general_user_when_administrator_keys_are_missing() {
    let pool = setup_test_db().await;
    let service = UserManagementService::new(pool.clone());
    let result = service.register_general_user("user", TEST_USER_PASSWORD).await;
    assert!(result.is_err());
    let users: i64 = sqlx::query_scalar(sql_queries::AUTH_COUNT_USERS).fetch_one(&pool).await.expect("count");
    assert_eq!(users, 0, "the common transaction must roll back");
}

#[tokio::test]
async fn should_give_recovery_code_and_own_database_when_admin_registers() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    let recovery_code = auth.register_admin_user("admin", TEST_ADMIN_PASSWORD).await.expect("register");
    assert!(!recovery_code.is_empty());

    let admin_keys = key_store::get_admin_keys(&pool).await.expect("get").expect("admin keys");
    let user_database = open_user_database(&pool, auth.user_db_dir(), admin_keys.user_id, TEST_ADMIN_PASSWORD)
        .await
        .expect("open admin database");
    assert!(count_categories(user_database.pool(), admin_keys.user_id).await > 0);
    user_database.close().await;

    auth.register_user("user", TEST_USER_PASSWORD).await.expect("register general user");
}

#[test]
fn should_remove_side_files_and_ignore_missing_ones() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = get_user_db_path(dir.path(), 5);
    std::fs::write(&path, b"x").expect("write");
    let mut wal = path.clone().into_os_string();
    wal.push("-wal");
    std::fs::write(&wal, b"x").expect("write wal");

    remove_user_database_files(dir.path(), 5).expect("remove");
    assert!(!path.exists());
    assert!(!PathBuf::from(wal).exists());
    remove_user_database_files(dir.path(), 5).expect("nothing left to remove");
}

#[tokio::test]
async fn should_open_with_new_password_only_when_password_is_changed() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", TEST_ADMIN_PASSWORD).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");

    service
        .update_general_user_with_password(user_id, TEST_USER_PASSWORD, None, Some(TEST_WRONG_PASSWORD))
        .await
        .expect("change password");

    let reopened = open_user_database(&pool, service.user_db_dir(), user_id, TEST_WRONG_PASSWORD)
        .await
        .expect("open with the new password");
    assert!(count_categories(reopened.pool(), user_id).await > 0, "the data must survive");
    reopened.close().await;
    let old = open_user_database(&pool, service.user_db_dir(), user_id, TEST_USER_PASSWORD).await;
    assert!(matches!(old, Err(UserDatabaseError::Key(DatabaseKeyError::WrongSecret))));
}

#[tokio::test]
async fn should_keep_sealed_keys_openable_when_admin_changes_password() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    auth.register_admin_user("admin", TEST_ADMIN_PASSWORD).await.expect("register admin");
    let admin_id = key_store::get_admin_keys(&pool).await.expect("get").expect("keys").user_id;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");

    service
        .update_admin_user_with_password(admin_id, TEST_ADMIN_PASSWORD, None, Some(TEST_WRONG_PASSWORD))
        .await
        .expect("change admin password");

    let admin_keys = key_store::get_admin_keys(&pool).await.expect("get").expect("keys");
    let aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, admin_id);
    let secret_key = unwrap_key(&admin_keys.password_wrap, TEST_WRONG_PASSWORD, &aad).expect("new password opens");
    let stored = key_store::get_user_database_key(&pool, user_id).await.expect("get").expect("row");
    crate::database_key::open_as_admin(&stored.admin_sealed_key, &secret_key).expect("sealed key still opens");
    assert!(unwrap_key(&admin_keys.password_wrap, TEST_ADMIN_PASSWORD, &aad).is_err());
}

#[tokio::test]
async fn should_remove_database_file_when_user_is_deleted() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", TEST_ADMIN_PASSWORD).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");
    service.register_general_user("other", TEST_USER_PASSWORD).await.expect("register other");
    let path = get_user_db_path(service.user_db_dir(), user_id);
    assert!(path.exists());

    service.delete_general_user(user_id).await.expect("delete");
    assert!(!path.exists());
    assert_eq!(key_store::get_user_database_key(&pool, user_id).await.expect("get"), None);
}

#[tokio::test]
async fn should_keep_an_existing_file_when_a_new_user_would_get_its_id() {
    let pool = setup_test_db().await;
    let admin_id = create_test_admin(&pool, "admin", TEST_ADMIN_PASSWORD).await;
    let service = UserManagementService::new(pool.clone());
    let taken_path = get_user_db_path(service.user_db_dir(), admin_id + 1);
    std::fs::create_dir_all(service.user_db_dir()).expect("create dir");
    std::fs::write(&taken_path, b"someone's household book").expect("write");

    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");

    assert_eq!(user_id, admin_id + 2);
    assert_eq!(std::fs::read(&taken_path).expect("read"), b"someone's household book");
}

#[tokio::test]
async fn should_refuse_to_open_when_the_database_file_is_missing() {
    let pool = setup_test_db().await;
    create_test_admin(&pool, "admin", TEST_ADMIN_PASSWORD).await;
    let service = UserManagementService::new(pool.clone());
    let user_id = service.register_general_user("user", TEST_USER_PASSWORD).await.expect("register");
    remove_user_database_files(service.user_db_dir(), user_id).expect("remove");

    let result = open_user_database(&pool, service.user_db_dir(), user_id, TEST_USER_PASSWORD).await;

    assert!(matches!(result, Err(UserDatabaseError::File(_))));
    assert!(!get_user_db_path(service.user_db_dir(), user_id).exists());
}

#[test]
fn should_find_only_user_database_files_when_the_folder_is_checked() {
    let user_db_dir = tempfile::tempdir().unwrap();
    assert!(!has_user_database_files(user_db_dir.path()));

    std::fs::write(user_db_dir.path().join("notes.sqlite3"), b"").unwrap();
    std::fs::write(user_db_dir.path().join("2.sqlite3-wal"), b"").unwrap();
    std::fs::write(user_db_dir.path().join("2.sqlite3.backup_before_recalc_20270101_000000_000"), b"").unwrap();
    assert!(!has_user_database_files(user_db_dir.path()));

    std::fs::write(user_db_dir.path().join("2.sqlite3.moving"), b"").unwrap();
    assert!(has_user_database_files(user_db_dir.path()));
    std::fs::remove_file(user_db_dir.path().join("2.sqlite3.moving")).unwrap();

    std::fs::write(get_user_db_path(user_db_dir.path(), 2), b"").unwrap();
    assert!(has_user_database_files(user_db_dir.path()));
}

#[test]
fn should_find_no_user_database_files_when_the_folder_does_not_exist() {
    let user_db_dir = tempfile::tempdir().unwrap();
    assert!(!has_user_database_files(&user_db_dir.path().join("missing")));
}

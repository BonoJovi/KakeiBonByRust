use super::*;
use sqlx::SqlitePool;
use crate::database_key::{generate_database_key, key_wrap_aad, seal_for_admin, generate_admin_key_pair, wrap_key, encode_admin_public_key};
use crate::consts::KEY_PURPOSE_USER_DATABASE;
use crate::test_helpers::database::{create_test_user, setup_test_db};

const TEST_PASSWORD: &str = "correct horse battery staple";
const TEST_RESET_DT: &str = "2027-01-01 10:00:00";

async fn setup_common_db() -> (SqlitePool, i64, i64) {
    let pool = setup_test_db().await;
    create_key_tables(&pool).await.expect("create key tables");
    // A plain user row: create_test_admin would already add admin keys.
    let admin_id = create_test_user(&pool, "admin", TEST_PASSWORD).await;
    let user_id = create_test_user(&pool, "user", TEST_PASSWORD).await;
    (pool, admin_id, user_id)
}

fn test_wrap(user_id: i64) -> WrappedKey {
    let key = generate_database_key();
    wrap_key(&key, TEST_PASSWORD, &key_wrap_aad(KEY_PURPOSE_USER_DATABASE, user_id)).expect("wrap")
}

fn test_sealed_key() -> String {
    let pair = generate_admin_key_pair();
    seal_for_admin(&generate_database_key(), &pair.public_key).expect("seal")
}

fn test_log_entry(admin_id: i64, user_id: i64) -> PasswordResetLogEntry {
    PasswordResetLogEntry {
        log_id: 0,
        admin_user_id: admin_id,
        admin_name: "admin".to_string(),
        target_user_id: user_id,
        target_name: "user".to_string(),
        reset_dt: TEST_RESET_DT.to_string(),
    }
}

#[tokio::test]
async fn should_read_back_user_database_key_when_added() {
    let (pool, _admin_id, user_id) = setup_common_db().await;
    let wrap = test_wrap(user_id);
    let sealed = test_sealed_key();
    add_user_database_key(&pool, user_id, &wrap, &sealed).await.expect("add");

    let stored = get_user_database_key(&pool, user_id).await.expect("get").expect("row");
    assert_eq!(stored.password_wrap, wrap);
    assert_eq!(stored.admin_sealed_key, sealed);
    assert_eq!(stored.password_reset_dt, None);
}

#[tokio::test]
async fn should_return_none_when_user_has_no_database_key() {
    let (pool, _admin_id, user_id) = setup_common_db().await;
    assert_eq!(get_user_database_key(&pool, user_id).await.expect("get"), None);
    assert_eq!(count_users_without_database_key(&pool).await.expect("count"), 2);
}

#[tokio::test]
async fn should_keep_reset_time_until_user_sets_own_password() {
    let (pool, _admin_id, user_id) = setup_common_db().await;
    add_user_database_key(&pool, user_id, &test_wrap(user_id), &test_sealed_key()).await.expect("add");

    reset_user_password_wrap(&pool, user_id, &test_wrap(user_id), TEST_RESET_DT).await.expect("reset");
    let after_reset = get_user_database_key(&pool, user_id).await.expect("get").expect("row");
    assert_eq!(after_reset.password_reset_dt.as_deref(), Some(TEST_RESET_DT));

    let own_wrap = test_wrap(user_id);
    update_user_password_wrap(&pool, user_id, &own_wrap).await.expect("update");
    let after_change = get_user_database_key(&pool, user_id).await.expect("get").expect("row");
    assert_eq!(after_change.password_reset_dt, None);
    assert_eq!(after_change.password_wrap, own_wrap);
}

#[tokio::test]
async fn should_delete_database_key_when_user_is_deleted() {
    let (pool, _admin_id, user_id) = setup_common_db().await;
    add_user_database_key(&pool, user_id, &test_wrap(user_id), &test_sealed_key()).await.expect("add");
    sqlx::query(sql_queries::USER_DELETE).bind(user_id).execute(&pool).await.expect("delete user");
    assert_eq!(get_user_database_key(&pool, user_id).await.expect("get"), None);
}

#[tokio::test]
async fn should_read_back_admin_keys_when_added() {
    let (pool, admin_id, _user_id) = setup_common_db().await;
    assert_eq!(get_admin_keys(&pool).await.expect("get"), None);

    let pair = generate_admin_key_pair();
    let admin_keys = AdminKeys {
        user_id: admin_id,
        public_key: encode_admin_public_key(&pair.public_key),
        password_wrap: test_wrap(admin_id),
        recovery_wrap: test_wrap(admin_id),
    };
    add_admin_keys(&pool, &admin_keys).await.expect("add");
    assert_eq!(get_admin_keys(&pool).await.expect("get"), Some(admin_keys.clone()));

    let new_wrap = test_wrap(admin_id);
    update_admin_password_wrap(&pool, &new_wrap).await.expect("update");
    let stored = get_admin_keys(&pool).await.expect("get").expect("row");
    assert_eq!(stored.password_wrap, new_wrap);
    assert_eq!(stored.recovery_wrap, admin_keys.recovery_wrap);
}

#[tokio::test]
async fn should_refuse_second_admin_key_pair() {
    let (pool, admin_id, _user_id) = setup_common_db().await;
    let admin_keys = AdminKeys {
        user_id: admin_id,
        public_key: encode_admin_public_key(&generate_admin_key_pair().public_key),
        password_wrap: test_wrap(admin_id),
        recovery_wrap: test_wrap(admin_id),
    };
    add_admin_keys(&pool, &admin_keys).await.expect("add");
    assert!(add_admin_keys(&pool, &admin_keys).await.is_err());
}

#[tokio::test]
async fn should_list_newest_first_when_resets_are_recorded() {
    let (pool, admin_id, user_id) = setup_common_db().await;
    add_password_reset_log(&pool, &test_log_entry(admin_id, user_id)).await.expect("first");
    let mut second = test_log_entry(admin_id, user_id);
    second.reset_dt = "2027-01-02 09:00:00".to_string();
    add_password_reset_log(&pool, &second).await.expect("second");

    let entries = list_password_reset_log(&pool).await.expect("list");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].reset_dt, second.reset_dt);
    assert_eq!(entries[1].reset_dt, TEST_RESET_DT);
}

#[tokio::test]
async fn should_refuse_to_change_or_delete_reset_record() {
    let (pool, admin_id, user_id) = setup_common_db().await;
    add_password_reset_log(&pool, &test_log_entry(admin_id, user_id)).await.expect("add");

    let update = sqlx::query(sql_queries::TEST_KEY_STORE_UPDATE_PASSWORD_RESET_LOG).execute(&pool).await;
    assert!(update.is_err());
    let delete = sqlx::query(sql_queries::TEST_KEY_STORE_DELETE_PASSWORD_RESET_LOG).execute(&pool).await;
    assert!(delete.is_err());
    assert_eq!(list_password_reset_log(&pool).await.expect("list").len(), 1);
}

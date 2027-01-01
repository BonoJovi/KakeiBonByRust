use super::*;
use std::path::Path;
use crate::consts::{COMMON_DB_FILE_NAME, ROLE_USER, USER_DB_DIR_NAME};
use crate::security::{generate_encryption_salt, hash_password};
use crate::services::auth::AuthService;
use crate::services::shop::add_shop;
use crate::services::user_management::UserManagementService;
use crate::types::shop::AddShopRequest;
use crate::types::session;
use crate::user_database::{get_user_db_path, open_admin_secret_key, open_user_database};

const TEST_ADMIN_PASSWORD: &str = "admin_password_1234567";
const TEST_USER_PASSWORD: &str = "user_password_12345678";
const TEST_RESET_PASSWORD: &str = "reset_password_1234567";
const TEST_ADMIN_ID: i64 = 1;
const TEST_USER_ID: i64 = 2;
const TEST_OTHER_USER_ID: i64 = 3;

/// A data directory like `~/.kakeibon` after running an older version:
/// the single database with an administrator and two general users, each
/// with default categories, the NONE account and one shop.
struct LegacySetup {
    _dir: tempfile::TempDir,
    legacy_path: std::path::PathBuf,
    user_db_dir: std::path::PathBuf,
    common: Database,
}

async fn open_new_database(path: &Path) -> Database {
    std::fs::File::create(path).expect("create database file");
    let db = Database::open_existing(path).await.expect("open database");
    db.migrate_all().await.expect("migrate");
    db
}

async fn add_legacy_user(pool: &SqlitePool, user_id: i64, name: &str, role: i64, password: &str) {
    let mut tx = pool.begin().await.expect("begin");
    sqlx::query(sql_queries::AUTH_INSERT_USER)
        .bind(user_id)
        .bind(name)
        .bind(hash_password(password).expect("hash"))
        .bind(role)
        .bind(generate_encryption_salt().as_slice())
        .execute(&mut *tx)
        .await
        .expect("insert user");
    crate::services::category::populate_default_categories_in_tx(&mut tx, user_id)
        .await
        .expect("categories");
    crate::services::account::initialize_none_account_in_tx(&mut tx, user_id)
        .await
        .expect("account");
    tx.commit().await.expect("commit");
    add_shop(pool, user_id, AddShopRequest {
        shop_name: format!("Shop of {}", name),
        memo: None,
        is_disabled: None,
    })
    .await
    .expect("shop");
}

async fn setup_legacy() -> LegacySetup {
    setup_legacy_with_admin_name("admin").await
}

async fn setup_legacy_with_admin_name(admin_name: &str) -> LegacySetup {
    let dir = tempfile::tempdir().expect("tempdir");
    let legacy_path = dir.path().join(crate::consts::DB_FILE_NAME);
    let legacy = open_new_database(&legacy_path).await;
    add_legacy_user(legacy.pool(), TEST_ADMIN_ID, admin_name, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await;
    add_legacy_user(legacy.pool(), TEST_USER_ID, "user", ROLE_USER, TEST_USER_PASSWORD).await;
    add_legacy_user(legacy.pool(), TEST_OTHER_USER_ID, "other", ROLE_USER, TEST_USER_PASSWORD).await;
    legacy.close().await;

    let common = open_new_database(&dir.path().join(COMMON_DB_FILE_NAME)).await;
    key_store::create_key_tables(common.pool()).await.expect("key tables");
    let user_db_dir = dir.path().join(USER_DB_DIR_NAME);
    LegacySetup { _dir: dir, legacy_path, user_db_dir, common }
}

fn user_management(setup: &LegacySetup) -> UserManagementService {
    UserManagementService::new(setup.common.pool().clone())
        .with_user_db_dir(setup.user_db_dir.clone())
        .with_legacy_db_path(setup.legacy_path.clone())
}

async fn prepare(setup: &LegacySetup, user_id: i64, role: i64, password: &str) -> Result<Option<Zeroizing<String>>, UserDatabaseError> {
    prepare_user_database(setup.common.pool(), &setup.user_db_dir, &setup.legacy_path, user_id, role, password).await
}

async fn count_by_user(pool: &SqlitePool, sql: &str, user_id: i64) -> i64 {
    sqlx::query_scalar(sql).bind(user_id).fetch_one(pool).await.expect("count")
}

async fn count_other_users_rows(pool: &SqlitePool, user_id: i64) -> i64 {
    let tables: Vec<String> = sqlx::query_scalar(sql_queries::TEST_LIST_TABLES_WITH_USER_ID)
        .fetch_all(pool)
        .await
        .expect("tables");
    assert!(tables.len() > 1);
    let mut total = 0;
    for table in tables {
        let sql = sql_queries::TEST_COUNT_OTHER_USERS_ROWS_TEMPLATE.replace("{table}", &table);
        total += count_by_user(pool, &sql, user_id).await;
    }
    total
}

#[tokio::test]
async fn should_copy_the_users_when_the_common_database_is_empty_and_an_older_one_exists() {
    let setup = setup_legacy().await;

    let copied = import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");

    assert!(copied);
    let users: i64 = sqlx::query_scalar(sql_queries::AUTH_COUNT_USERS)
        .fetch_one(setup.common.pool())
        .await
        .expect("count users");
    assert_eq!(users, 3);
    let auth = AuthService::new(setup.common.pool().clone());
    let user = auth.authenticate_user("user", TEST_USER_PASSWORD).await.expect("authenticate");
    assert!(user.is_some(), "the password hash must come along");
    assert_eq!(count_by_user(setup.common.pool(), sql_queries::TEST_COUNT_SHOPS_BY_USER, TEST_USER_ID).await, 0);
}

#[tokio::test]
async fn should_not_copy_when_the_common_database_already_has_users() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");

    let copied = import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("second import");

    assert!(!copied);
}

#[tokio::test]
async fn should_do_nothing_when_there_is_no_older_database() {
    let setup = setup_legacy().await;
    std::fs::remove_file(&setup.legacy_path).expect("remove");

    let copied = import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");

    assert!(!copied);
}

#[tokio::test]
async fn should_move_only_the_users_own_rows_when_they_log_in_the_first_time() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");

    let recovery_code = prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");
    assert!(recovery_code.is_some(), "the administrator's first login creates the keys");
    let recovery_code = prepare(&setup, TEST_USER_ID, ROLE_USER, TEST_USER_PASSWORD).await.expect("user");
    assert!(recovery_code.is_none());

    let user_database = open_user_database(setup.common.pool(), &setup.user_db_dir, TEST_USER_ID, TEST_USER_PASSWORD)
        .await
        .expect("open");
    let pool = user_database.pool();
    assert_eq!(count_by_user(pool, sql_queries::TEST_COUNT_SHOPS_BY_USER, TEST_USER_ID).await, 1);
    assert!(count_by_user(pool, sql_queries::TEST_COUNT_CATEGORY1_BY_USER, TEST_USER_ID).await > 0);
    assert_eq!(count_other_users_rows(pool, TEST_USER_ID).await, 0);
    user_database.close().await;

    let bytes = std::fs::read(get_user_db_path(&setup.user_db_dir, TEST_USER_ID)).expect("read");
    assert!(!bytes.starts_with(b"SQLite format 3"), "the user database must be encrypted");
}

#[tokio::test]
async fn should_refuse_a_general_user_when_the_administrator_has_not_logged_in() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");

    let result = prepare(&setup, TEST_USER_ID, ROLE_USER, TEST_USER_PASSWORD).await;

    assert!(matches!(result, Err(UserDatabaseError::NoAdminKeys)));
    assert!(!get_user_db_path(&setup.user_db_dir, TEST_USER_ID).exists());
}

#[tokio::test]
async fn should_delete_the_older_database_only_when_every_user_has_moved() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");

    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");
    prepare(&setup, TEST_USER_ID, ROLE_USER, TEST_USER_PASSWORD).await.expect("user");
    assert!(setup.legacy_path.exists());

    prepare(&setup, TEST_OTHER_USER_ID, ROLE_USER, TEST_USER_PASSWORD).await.expect("other");
    assert!(!setup.legacy_path.exists());
}

#[tokio::test]
async fn should_delete_the_older_unencrypted_backups_with_the_older_database() {
    let setup = setup_legacy().await;
    let dir = setup.legacy_path.parent().expect("dir").to_path_buf();
    let backup = dir.join(format!("{}{}20261231_120000_000", crate::consts::DB_FILE_NAME, RECALCULATION_BACKUP_MARKER));
    let journal = dir.join(format!("{}{}20261231_120000_000.changes.json", crate::consts::DB_FILE_NAME, RECALCULATION_BACKUP_MARKER));
    std::fs::write(&backup, b"everyone's data").expect("backup");
    std::fs::write(&journal, b"{}").expect("journal");
    let numbered = dir.join(format!("{}{}20261231_120000_2", crate::consts::DB_FILE_NAME, RECALCULATION_BACKUP_MARKER));
    std::fs::write(&numbered, b"everyone's data").expect("numbered backup");
    let archive = dir.join(format!("{}{}20261231_120000_000.7z", crate::consts::DB_FILE_NAME, RECALCULATION_BACKUP_MARKER));
    std::fs::write(&archive, b"the user's own archive").expect("archive");
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");

    for (user_id, role, password) in [
        (TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD),
        (TEST_USER_ID, ROLE_USER, TEST_USER_PASSWORD),
    ] {
        prepare(&setup, user_id, role, password).await.expect("move");
    }
    assert!(backup.exists(), "kept while someone has not moved");
    prepare(&setup, TEST_OTHER_USER_ID, ROLE_USER, TEST_USER_PASSWORD).await.expect("other");

    assert!(!backup.exists());
    assert!(!journal.exists());
    assert!(!numbered.exists());
    assert!(archive.exists(), "a file the app did not make stays");
    assert!(dir.join(COMMON_DB_FILE_NAME).exists());
}

#[tokio::test]
async fn should_do_nothing_when_the_user_has_already_moved() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("first");

    let recovery_code = prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("second");

    assert!(recovery_code.is_none());
}

#[tokio::test]
async fn should_leave_no_key_and_no_file_when_the_move_fails() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    std::fs::write(&setup.legacy_path, b"not a database").expect("break the older database");

    let result = prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await;

    assert!(result.is_err());
    assert!(key_store::get_admin_keys(setup.common.pool()).await.expect("admin keys").is_none());
    assert!(key_store::get_user_database_key(setup.common.pool(), TEST_ADMIN_ID).await.expect("key").is_none());
    assert!(!get_user_db_path(&setup.user_db_dir, TEST_ADMIN_ID).exists());
}

#[tokio::test]
async fn should_move_the_users_rows_when_the_administrator_resets_their_password() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");
    let admin_secret_key = open_admin_secret_key(setup.common.pool(), TEST_ADMIN_ID, TEST_ADMIN_PASSWORD)
        .await
        .expect("open admin key")
        .expect("admin key");
    let service = user_management(&setup);
    let admin = session::User { user_id: TEST_ADMIN_ID, name: "admin".to_string(), role: ROLE_ADMIN };

    service
        .reset_general_user_password(&admin, &admin_secret_key, TEST_USER_ID, TEST_RESET_PASSWORD, None)
        .await
        .expect("reset");

    let user_database = open_user_database(setup.common.pool(), &setup.user_db_dir, TEST_USER_ID, TEST_RESET_PASSWORD)
        .await
        .expect("open with the new password");
    assert_eq!(count_by_user(user_database.pool(), sql_queries::TEST_COUNT_SHOPS_BY_USER, TEST_USER_ID).await, 1);
    user_database.close().await;
    let stored = key_store::get_user_database_key(setup.common.pool(), TEST_USER_ID)
        .await
        .expect("key")
        .expect("key row");
    assert!(stored.password_reset_dt.is_some());
}

#[tokio::test]
async fn should_leave_a_moved_users_file_alone_when_the_common_database_was_lost() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");
    let path = get_user_db_path(&setup.user_db_dir, TEST_ADMIN_ID);
    let moved = std::fs::read(&path).expect("read");

    // A new, empty common database next to the same files, as after losing it.
    let lost_dir = tempfile::tempdir().expect("tempdir");
    let common = open_new_database(&lost_dir.path().join(COMMON_DB_FILE_NAME)).await;
    key_store::create_key_tables(common.pool()).await.expect("key tables");
    import_legacy_users(common.pool(), &setup.legacy_path).await.expect("import again");
    let result = prepare_user_database(
        common.pool(), &setup.user_db_dir, &setup.legacy_path, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD,
    ).await;

    assert!(matches!(result, Err(UserDatabaseError::File(_))), "{:?}", result.err());
    assert_eq!(std::fs::read(&path).expect("read again"), moved);
}

#[tokio::test]
async fn should_keep_an_older_database_put_back_after_every_user_has_moved() {
    let setup = setup_legacy().await;
    let saved = std::fs::read(&setup.legacy_path).expect("save a copy");
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    for (user_id, role, password) in [
        (TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD),
        (TEST_USER_ID, ROLE_USER, TEST_USER_PASSWORD),
        (TEST_OTHER_USER_ID, ROLE_USER, TEST_USER_PASSWORD),
    ] {
        prepare(&setup, user_id, role, password).await.expect("move");
    }
    assert!(!setup.legacy_path.exists());

    std::fs::write(&setup.legacy_path, saved).expect("put the copy back");
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("start again");
    remove_legacy_database_if_all_moved(setup.common.pool(), &setup.legacy_path).await;

    assert!(setup.legacy_path.exists());
}

#[tokio::test]
async fn should_drop_the_rows_of_a_user_deleted_before_moving() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");

    user_management(&setup).delete_general_user(TEST_OTHER_USER_ID).await.expect("delete");

    let legacy = Database::open_existing(&setup.legacy_path).await.expect("older database is still needed");
    assert_eq!(count_by_user(legacy.pool(), sql_queries::TEST_COUNT_SHOPS_BY_USER, TEST_OTHER_USER_ID).await, 0);
    assert_eq!(count_by_user(legacy.pool(), sql_queries::TEST_COUNT_SHOPS_BY_USER, TEST_USER_ID).await, 1);
    legacy.close().await;
}

#[tokio::test]
async fn should_accept_the_recovery_code_when_the_older_admin_name_has_surrounding_spaces() {
    let setup = setup_legacy_with_admin_name("admin ").await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    let recovery_code = prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD)
        .await
        .expect("admin")
        .expect("recovery code");

    user_management(&setup)
        .reset_admin_password_with_recovery_code("admin ", &recovery_code, TEST_RESET_PASSWORD)
        .await
        .expect("reset with the recovery code");
}

#[tokio::test]
async fn should_leave_no_file_when_a_reset_that_moves_the_user_fails_afterwards() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");
    let admin_secret_key = open_admin_secret_key(setup.common.pool(), TEST_ADMIN_ID, TEST_ADMIN_PASSWORD)
        .await
        .expect("open admin key")
        .expect("admin key");
    let service = user_management(&setup);
    let admin = session::User { user_id: TEST_ADMIN_ID, name: "admin".to_string(), role: ROLE_ADMIN };

    // Renaming to a name already taken fails after the move.
    let failed = service
        .reset_general_user_password(&admin, &admin_secret_key, TEST_USER_ID, TEST_RESET_PASSWORD, Some("other"))
        .await;
    assert!(failed.is_err());
    assert!(!get_user_db_path(&setup.user_db_dir, TEST_USER_ID).exists());
    assert!(!crate::user_database::get_moving_user_db_path(&setup.user_db_dir, TEST_USER_ID).exists());

    prepare(&setup, TEST_USER_ID, ROLE_USER, TEST_USER_PASSWORD).await.expect("the user can still move at login");
}

#[tokio::test]
async fn should_finish_the_rename_at_login_when_the_app_stopped_after_the_commit() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");
    let path = get_user_db_path(&setup.user_db_dir, TEST_ADMIN_ID);
    let moving_path = crate::user_database::get_moving_user_db_path(&setup.user_db_dir, TEST_ADMIN_ID);
    std::fs::rename(&path, &moving_path).expect("as if the rename never ran");

    let user_database = open_user_database(setup.common.pool(), &setup.user_db_dir, TEST_ADMIN_ID, TEST_ADMIN_PASSWORD)
        .await
        .expect("open");

    assert_eq!(count_by_user(user_database.pool(), sql_queries::TEST_COUNT_SHOPS_BY_USER, TEST_ADMIN_ID).await, 1);
    user_database.close().await;
    assert!(path.exists());
}

#[tokio::test]
async fn should_not_touch_the_moving_file_when_another_run_already_committed_the_key() {
    let setup = setup_legacy().await;
    import_legacy_users(setup.common.pool(), &setup.legacy_path).await.expect("import");
    prepare(&setup, TEST_ADMIN_ID, ROLE_ADMIN, TEST_ADMIN_PASSWORD).await.expect("admin");
    let path = get_user_db_path(&setup.user_db_dir, TEST_ADMIN_ID);
    let moving_path = crate::user_database::get_moving_user_db_path(&setup.user_db_dir, TEST_ADMIN_ID);
    std::fs::rename(&path, &moving_path).expect("as if the winner has not renamed yet");
    let admin_public_key = crate::user_database::get_admin_public_key(setup.common.pool()).await.expect("public key");

    let mut tx = setup.common.pool().begin().await.expect("begin");
    let result = move_legacy_user_data(
        &mut tx, &setup.user_db_dir, &setup.legacy_path, TEST_ADMIN_ID, TEST_ADMIN_PASSWORD, &admin_public_key,
    ).await;

    assert!(result.is_err());
    assert!(moving_path.exists());
}

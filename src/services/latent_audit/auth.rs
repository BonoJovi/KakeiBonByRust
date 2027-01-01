//! Latent-audit 2026-09 regression tests for `services::auth`.
//!
//! Each test pins a bug found in the 2026-09 latent-bug audit. The bugs are
//! fixed, and the tests run in the normal `cargo test` suite.

use super::*;
use crate::api_error::ApiError;
use crate::test_helpers::database::setup_test_db;

/// Build a credential of at least MIN_PASSWORD_LENGTH characters at runtime
/// (same shape as `tests::test_credential`).
fn test_credential() -> String {
    let letters: String = ('a'..='p').collect();
    format!("{}{}", letters.to_uppercase(), letters)
}

async fn count_users(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM USERS")
        .fetch_one(pool)
        .await
        .expect("count users")
}

// ---------------------------------------------------------------------------
// L25 — register_admin / register_user do not validate the username
// ---------------------------------------------------------------------------

/// L25 — register_admin_user / register_user accept an empty or
/// whitespace-only username (no validation at all on the setup path).
/// Expected: blank usernames are rejected and no USERS row is created.
#[tokio::test]
async fn latent_l25_register_rejects_blank_username() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    let credential = test_credential();

    for name in ["", "   "] {
        let r = auth.register_admin_user(name, &credential).await;
        assert!(r.is_err(), "register_admin_user({:?}) must be rejected", name);
    }
    assert_eq!(count_users(&pool).await, 0, "no admin row may be created for a blank name");

    auth.register_admin_user("admin", &credential).await.unwrap();
    let r = auth.register_user("   ", &credential).await;
    assert!(r.is_err(), "register_user(blank) must be rejected");
    assert_eq!(count_users(&pool).await, 1);
}

/// L25 — the setup path skips the MAX_NAME_LEN guard that
/// user_management applies, so an over-long name is stored.
/// Expected: a name longer than MAX_NAME_LEN chars is rejected.
#[tokio::test]
async fn latent_l25_register_rejects_overlong_username() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    let credential = test_credential();
    let too_long = "あ".repeat(crate::consts::MAX_NAME_LEN + 1);

    let r = auth.register_admin_user(&too_long, &credential).await;
    assert!(r.is_err(), "over-long admin name must be rejected");
    assert_eq!(count_users(&pool).await, 0);

    auth.register_admin_user("admin", &credential).await.unwrap();
    let r = auth.register_user(&too_long, &credential).await;
    assert!(r.is_err(), "over-long user name must be rejected");
    assert_eq!(count_users(&pool).await, 1);
}

/// L25 — a duplicate username on register_user surfaces the raw sqlx
/// "UNIQUE constraint failed" message under the generic `database` code.
/// Expected: it maps to the structured `duplicate_name` ApiError code.
#[tokio::test]
async fn latent_l25_register_duplicate_name_maps_to_duplicate_code() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    let credential = test_credential();

    auth.register_admin_user("admin", &credential).await.unwrap();
    let err = auth
        .register_user("admin", &credential)
        .await
        .expect_err("duplicate username must fail");
    let api: ApiError = err.into();

    assert_eq!(
        api.code,
        ApiError::CODE_DUPLICATE_NAME,
        "duplicate name must map to duplicate_name, got code={} message={}",
        api.code,
        api.message
    );
    assert!(
        !api.message.contains("UNIQUE constraint failed"),
        "raw sqlx message leaked: {}",
        api.message
    );
}

// ---------------------------------------------------------------------------
// L26 — post-registration seeding is outside the user-creation transaction
// ---------------------------------------------------------------------------

/// L26 — register_admin_user commits the USERS row before seeding default
/// categories; if seeding fails the error is returned but the user row
/// stays, so setup is "completed" (has_users()=true) with no categories and
/// cannot be retried.
///
/// Each user's rows now go into their own database, created fresh while
/// registering, so the failure is injected where that database is made: a
/// plain file stands where the users' directory should be.
/// Expected: registration fails AND leaves no user row behind (atomic).
#[tokio::test]
async fn latent_l26_admin_category_seed_failure_rolls_back_user() {
    let pool = setup_test_db().await;
    let blocked = blocked_user_db_dir();
    let auth = AuthService::with_user_db_dir(pool.clone(), blocked.path().join("users"));

    let r = auth.register_admin_user("admin", &test_credential()).await;
    assert!(r.is_err(), "precondition: the user database failure must surface as Err");

    assert_eq!(
        count_users(&pool).await,
        0,
        "user row must not survive a failed seeding (registration must be atomic)"
    );
    assert!(
        !auth.has_users().await.unwrap(),
        "setup must remain retryable after a seeding failure"
    );
}

/// L26 — the administrator's key pair is created in the same common
/// transaction as the user row, so it must be rolled back too; otherwise a
/// retried setup would fail on the one-row ADMIN_KEYS table.
#[tokio::test]
async fn latent_l26_admin_none_account_failure_rolls_back_user_and_categories() {
    let pool = setup_test_db().await;
    let blocked = blocked_user_db_dir();
    let auth = AuthService::with_user_db_dir(pool.clone(), blocked.path().join("users"));

    let r = auth.register_admin_user("admin", &test_credential()).await;
    assert!(r.is_err(), "precondition: the user database failure must surface as Err");

    assert_eq!(count_users(&pool).await, 0, "user row must be rolled back");
    let admin_keys = crate::services::key_store::get_admin_keys(&pool).await.unwrap();
    assert!(admin_keys.is_none(), "the admin key pair must be rolled back with the user");

    let retry = AuthService::new(pool.clone());
    retry.register_admin_user("admin", &test_credential()).await
        .expect("setup can be retried");
}

/// L26 — register_user (general-user setup) has the same non-atomic shape.
/// Expected: a failure leaves no general-user row behind, so
/// has_general_users() stays false and the setup step can be retried.
#[tokio::test]
async fn latent_l26_register_user_seed_failure_rolls_back_user() {
    let pool = setup_test_db().await;
    let credential = test_credential();
    AuthService::new(pool.clone()).register_admin_user("admin", &credential).await.unwrap();

    let blocked = blocked_user_db_dir();
    let auth = AuthService::with_user_db_dir(pool.clone(), blocked.path().join("users"));
    let r = auth.register_user("member", &credential).await;
    assert!(r.is_err(), "precondition: the user database failure must surface as Err");

    assert!(
        !auth.has_general_users().await.unwrap(),
        "general-user row must not survive a failed seeding"
    );
    assert_eq!(count_users(&pool).await, 1);
}

/// A temp directory whose `users` entry is a plain file, so no user
/// database can be created under it.
fn blocked_user_db_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("users"), b"not a directory").expect("block users dir");
    dir
}

// ---------------------------------------------------------------------------
// scan2-C1 — setup keeps surrounding whitespace in usernames
// ---------------------------------------------------------------------------

/// C1 — register_admin_user / register_user store a username with surrounding
/// whitespace verbatim ("bono " typed via IME), while login looks the name up
/// exactly and the edit screen trims it: the user is locked out with the
/// visible name, or silently renamed on the next profile edit.
/// Expected: the setup paths either reject surrounding whitespace or store
/// the trimmed name, so logging in with the visible name works.
#[tokio::test]
async fn latent_scan2_c1_register_does_not_keep_surrounding_whitespace() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    let credential = test_credential();

    let cases = [("bono ", "bono", true), ("\u{3000}member", "member", false)];
    for (typed, visible, admin) in cases {
        let r = if admin {
            auth.register_admin_user(typed, &credential).await.map(|_| ())
        } else {
            auth.register_user(typed, &credential).await
        };
        if r.is_err() {
            // Rejecting surrounding whitespace is an acceptable fix; the
            // admin must still exist for the register_user case below.
            if admin {
                auth.register_admin_user(visible, &credential).await.unwrap();
            }
            continue;
        }
        let stored: Vec<String> = sqlx::query_scalar("SELECT NAME FROM USERS")
            .fetch_all(&pool)
            .await
            .expect("names");
        assert!(
            stored.iter().all(|n| n.trim() == n.as_str()),
            "stored username keeps surrounding whitespace: {:?}",
            stored
        );
        let login = auth.authenticate_user(visible, &credential).await.unwrap();
        assert!(login.is_some(), "login with the visible name {:?} must succeed", visible);
    }
}

/// C1 — both setup paths reject a username with surrounding whitespace
/// (the frontend trims before sending, so this is the backend guard).
#[tokio::test]
async fn latent_scan2_c1_register_rejects_surrounding_whitespace() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    let credential = test_credential();

    assert!(matches!(
        auth.register_admin_user("bono ", &credential).await,
        Err(AuthError::Validation(_))
    ));
    auth.register_admin_user("bono", &credential).await.unwrap();
    assert!(matches!(
        auth.register_user("\u{3000}member", &credential).await,
        Err(AuthError::Validation(_))
    ));
    assert_eq!(count_users(&pool).await, 1);
}

/// C1 — login with a stray surrounding space falls back to the trimmed
/// name, and an account stored with whitespace by an older build can still
/// log in with its exact name.
#[tokio::test]
async fn latent_scan2_c1_login_falls_back_to_trimmed_name() {
    let pool = setup_test_db().await;
    let auth = AuthService::new(pool.clone());
    let credential = test_credential();
    auth.register_admin_user("bono", &credential).await.unwrap();
    auth.register_user("legacy", &credential).await.unwrap();
    sqlx::query("UPDATE USERS SET NAME = 'legacy ' WHERE NAME = 'legacy'")
        .execute(&pool)
        .await
        .expect("simulate a pre-fix name");

    let typed_with_space = auth.authenticate_user(" bono ", &credential).await.unwrap();
    assert_eq!(typed_with_space.map(|u| u.name).as_deref(), Some("bono"));
    let legacy_exact = auth.authenticate_user("legacy ", &credential).await.unwrap();
    assert_eq!(legacy_exact.map(|u| u.name).as_deref(), Some("legacy "));
    assert!(auth.authenticate_user("bono ", "wrong-password-0000").await.unwrap().is_none());
}

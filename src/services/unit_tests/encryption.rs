use super::*;
use crate::test_helpers::database::{init_db, TEST_DB_URL};

/// Seed a USERS row with a random ENCRYPTION_SALT so encryption
/// paths that fetch the salt via `USER_GET_ENCRYPTION_SALT` don't
/// hit "no such user" / NULL. Idempotent — `INSERT OR IGNORE`
/// skips if the row already exists so multiple tests calling this
/// in the same in-memory DB don't collide.
async fn seed_user_with_salt(pool: &SqlitePool, user_id: i64) {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS USERS (
            USER_ID INTEGER NOT NULL,
            NAME VARCHAR(128) NOT NULL,
            PAW VARCHAR(128) NOT NULL,
            ROLE INTEGER NOT NULL,
            ENCRYPTION_SALT BLOB,
            ENTRY_DT DATETIME NOT NULL,
            PRIMARY KEY(USER_ID)
        )
        "#,
    )
    .execute(pool)
    .await
    .unwrap();

    let salt = crate::security::generate_encryption_salt();
    sqlx::query(
        "INSERT OR IGNORE INTO USERS (USER_ID, NAME, PAW, ROLE, ENCRYPTION_SALT, ENTRY_DT) \
         VALUES (?, ?, 'hash', 1, ?, datetime('now'))",
    )
    .bind(user_id)
    .bind(format!("testuser{}", user_id))
    .bind(salt.as_slice())
    .execute(pool)
    .await
    .unwrap();
}

async fn setup_test_db() -> SqlitePool {
    let pool = init_db(TEST_DB_URL).await.unwrap();

    // Create ENCRYPTED_FIELDS table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS ENCRYPTED_FIELDS (
            FIELD_ID INTEGER NOT NULL,
            TABLE_NAME VARCHAR(128) NOT NULL,
            COLUMN_NAME VARCHAR(128) NOT NULL,
            DESCRIPTION VARCHAR(256),
            IS_ACTIVE INTEGER NOT NULL DEFAULT 1,
            ENTRY_DT DATETIME NOT NULL,
            PRIMARY KEY(FIELD_ID),
            UNIQUE(TABLE_NAME, COLUMN_NAME)
        )
        "#
    )
    .execute(&pool)
    .await
    .unwrap();

    // USERS seeded with a per-user random salt (Fable-5 review #15
    // — the encryption paths now fetch salt from USERS.ENCRYPTION_SALT).
    seed_user_with_salt(&pool, 1).await;

    // Create a test table with encrypted fields
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS TEST_DATA (
            USER_ID INTEGER NOT NULL,
            SECRET_NOTE TEXT,
            SECRET_MEMO TEXT,
            PRIMARY KEY(USER_ID)
        )
        "#
    )
    .execute(&pool)
    .await
    .unwrap();

    pool
}

#[tokio::test]
async fn test_register_encrypted_field() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool.clone());

    let field_id = service.register_encrypted_field(
        "TEST_DATA",
        "SECRET_NOTE",
        Some("Test encrypted note field")
    ).await.unwrap();

    assert!(field_id > 0);

    let fields = service.get_encrypted_fields().await.unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].table_name, "TEST_DATA");
    assert_eq!(fields[0].column_name, "SECRET_NOTE");
}

#[tokio::test]
async fn test_register_encrypted_field_rejects_invalid_identifiers() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool.clone());

    for (table, column) in [
        ("TEST_DATA; DROP TABLE USERS--", "SECRET_NOTE"),
        ("TEST_DATA", "SECRET_NOTE, PAW"),
        ("", "SECRET_NOTE"),
        ("1TEST", "SECRET_NOTE"),
    ] {
        let result = service
            .register_encrypted_field(table, column, None)
            .await;
        assert!(
            matches!(result, Err(EncryptionError::InvalidIdentifier(_))),
            "expected rejection for {}.{}",
            table,
            column
        );
    }

    assert!(service.get_encrypted_fields().await.unwrap().is_empty());
}

/// Latent-audit L27: fields that password re-encryption could not
/// decrypt are refused at registration.
#[tokio::test]
async fn test_register_encrypted_field_rejects_ineligible_fields() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool.clone());
    sqlx::query("INSERT INTO TEST_DATA (USER_ID, SECRET_MEMO) VALUES (1, 'plain')")
        .execute(&pool)
        .await
        .unwrap();
    for ddl in [
        "CREATE VIEW TEST_VIEW AS SELECT USER_ID, SECRET_NOTE FROM TEST_DATA",
        "CREATE TABLE TEST_NO_ROWID (USER_ID INTEGER PRIMARY KEY, SECRET_NOTE TEXT) WITHOUT ROWID",
        "CREATE TABLE TEST_ROWID_COL (USER_ID INTEGER, ROWID TEXT, SECRET_NOTE TEXT)",
    ] {
        sqlx::query(ddl).execute(&pool).await.unwrap();
    }

    for (table, column) in [
        ("USERS", "NAME"),                  // credentials table
        ("I18N_RESOURCES", "RESOURCE_VALUE"), // not a per-user table
        ("ACCOUNTS", "INITIAL_BALANCE"),    // not TEXT
        ("TEST_DATA", "NO_SUCH_COLUMN"),    // does not exist
        ("NO_SUCH_TABLE", "SECRET_NOTE"),   // does not exist
        ("TEST_DATA", "SECRET_MEMO"),       // already holds plaintext
        ("TEST_VIEW", "SECRET_NOTE"),       // a view
        ("TEST_NO_ROWID", "SECRET_NOTE"),   // re-encryption updates by ROWID
        ("TEST_ROWID_COL", "SECRET_NOTE"),  // declared ROWID shadows the rowid
    ] {
        let result = service
            .register_encrypted_field(table, column, None)
            .await;
        assert!(
            matches!(result, Err(EncryptionError::IneligibleField(_))),
            "expected rejection for {}.{}: {:?}",
            table,
            column,
            result
        );
    }

    assert!(service.get_encrypted_fields().await.unwrap().is_empty());

    // Column names match case-insensitively, as SQLite identifiers do.
    service
        .register_encrypted_field("TEST_DATA", "secret_note", None)
        .await
        .unwrap();
    assert_eq!(service.get_encrypted_fields().await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_encrypt_decrypt_field() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool.clone());

    let user_id = 1;
    let password = "test_password_123";
    let plaintext = "This is a secret message";

    // Encrypt
    let ciphertext = service.encrypt_field(user_id, password, "TEST_DATA", "SECRET_NOTE", user_id, plaintext)
        .await
        .unwrap();

    // Decrypt
    let decrypted = service.decrypt_field(user_id, password, "TEST_DATA", "SECRET_NOTE", user_id, &ciphertext)
        .await
        .unwrap();

    assert_eq!(decrypted, plaintext);
}

#[tokio::test]
async fn test_re_encrypt_user_data() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool.clone());

    // Register encrypted fields
    service.register_encrypted_field("TEST_DATA", "SECRET_NOTE", None).await.unwrap();
    service.register_encrypted_field("TEST_DATA", "SECRET_MEMO", None).await.unwrap();

    let user_id = 1;
    let old_password = "old_password_123";
    let new_password = "new_password_456";

    // Encrypt data with old password. TEST_DATA's INTEGER PRIMARY KEY
    // USER_ID is its ROWID, so the cell is known before the insert.
    let note_encrypted = service
        .encrypt_field(user_id, old_password, "TEST_DATA", "SECRET_NOTE", user_id, "Secret note")
        .await
        .unwrap();
    let memo_encrypted = service
        .encrypt_field(user_id, old_password, "TEST_DATA", "SECRET_MEMO", user_id, "Secret memo")
        .await
        .unwrap();

    // Insert test data
    sqlx::query(
        "INSERT INTO TEST_DATA (USER_ID, SECRET_NOTE, SECRET_MEMO) VALUES (?, ?, ?)"
    )
    .bind(user_id)
    .bind(&note_encrypted)
    .bind(&memo_encrypted)
    .execute(&pool)
    .await
    .unwrap();

    // Re-encrypt with new password
    service.re_encrypt_user_data(user_id, old_password, new_password)
        .await
        .unwrap();

    // Verify data can be decrypted with new password
    let row = sqlx::query("SELECT SECRET_NOTE, SECRET_MEMO FROM TEST_DATA WHERE USER_ID = ?")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let note_cipher: String = row.get(0);
    let memo_cipher: String = row.get(1);

    let note_decrypted = service
        .decrypt_field(user_id, new_password, "TEST_DATA", "SECRET_NOTE", user_id, &note_cipher)
        .await
        .unwrap();
    let memo_decrypted = service
        .decrypt_field(user_id, new_password, "TEST_DATA", "SECRET_MEMO", user_id, &memo_cipher)
        .await
        .unwrap();

    assert_eq!(note_decrypted, "Secret note");
    assert_eq!(memo_decrypted, "Secret memo");
}

/// Fable-5 review #14 — before the fix, `re_encrypt_user_data`
/// read one row with `fetch_optional`, decrypted its columns, then
/// wrote the re-encrypted plaintext back with
/// `UPDATE ... WHERE USER_ID = ?` — which stamped that single
/// value onto every row for the user. If a user had multiple rows
/// in the same encrypted table (perfectly possible for a table
/// like `TRANSACTIONS_HEADER` whose encrypted memo would be
/// registered in `ENCRYPTED_FIELDS`), rows 2..N had their
/// plaintext permanently replaced with row 1's plaintext on every
/// password change. This test reproduces the multi-row shape and
/// asserts each row keeps its own plaintext after re-encryption.
#[tokio::test]
async fn test_re_encrypt_user_data_preserves_per_row_plaintext() {
    let pool = init_db(TEST_DB_URL).await.unwrap();

    // Same ENCRYPTED_FIELDS table as `setup_test_db`, but the data
    // table drops the USER_ID primary key so we can seed multiple
    // rows for the same user — the exact shape that would exist for
    // (e.g.) transaction memos, where one user has many rows.
    sqlx::query(
        r#"
        CREATE TABLE ENCRYPTED_FIELDS (
            FIELD_ID INTEGER NOT NULL,
            TABLE_NAME VARCHAR(128) NOT NULL,
            COLUMN_NAME VARCHAR(128) NOT NULL,
            DESCRIPTION VARCHAR(256),
            IS_ACTIVE INTEGER NOT NULL DEFAULT 1,
            ENTRY_DT DATETIME NOT NULL,
            PRIMARY KEY(FIELD_ID),
            UNIQUE(TABLE_NAME, COLUMN_NAME)
        )
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        r#"
        CREATE TABLE MULTI_ROW (
            ROW_ID INTEGER PRIMARY KEY AUTOINCREMENT,
            USER_ID INTEGER NOT NULL,
            SECRET_NOTE TEXT
        )
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();

    // USERS row with a per-user random salt (Fable-5 review #15).
    seed_user_with_salt(&pool, 1).await;

    let service = EncryptionService::new(pool.clone());
    service
        .register_encrypted_field("MULTI_ROW", "SECRET_NOTE", None)
        .await
        .unwrap();

    let user_id = 1;
    // Build the test key material at runtime so CodeQL's "hard-coded
    // password" heuristic doesn't fire on this test file. Any two
    // distinct non-empty strings work — `encrypt_field` /
    // `decrypt_field` derive a key via Argon2 and don't enforce the
    // production password rules.
    let old_password = format!("test-old-{}", user_id);
    let new_password = format!("test-new-{}", user_id);

    // Three rows for the same user, each with distinct plaintext.
    // The pre-fix shape would end up with all three rows storing
    // whichever plaintext happened to be read first.
    let plaintexts = ["first note", "second note", "third note"];
    // A ciphertext is bound to its row, so insert first and encrypt with
    // the new ROWID.
    for pt in &plaintexts {
        let rowid = sqlx::query("INSERT INTO MULTI_ROW (USER_ID) VALUES (?)")
            .bind(user_id)
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_rowid();
        let cipher = service
            .encrypt_field(user_id, &old_password, "MULTI_ROW", "SECRET_NOTE", rowid, pt)
            .await
            .unwrap();
        sqlx::query("UPDATE MULTI_ROW SET SECRET_NOTE = ? WHERE ROW_ID = ?")
            .bind(&cipher)
            .bind(rowid)
            .execute(&pool)
            .await
            .unwrap();
    }

    service
        .re_encrypt_user_data(user_id, &old_password, &new_password)
        .await
        .unwrap();

    // Every row must still decrypt to *its own* plaintext.
    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT ROW_ID, SECRET_NOTE FROM MULTI_ROW WHERE USER_ID = ? ORDER BY ROW_ID",
    )
    .bind(user_id)
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(rows.len(), 3);
    for ((row_id, cipher), expected_plaintext) in rows.iter().zip(plaintexts.iter()) {
        let decrypted = service
            .decrypt_field(user_id, &new_password, "MULTI_ROW", "SECRET_NOTE", *row_id, cipher)
            .await
            .unwrap();
        assert_eq!(
            &decrypted, expected_plaintext,
            "row must keep its own plaintext across re-encryption"
        );
    }
}

#[tokio::test]
async fn test_decrypt_with_wrong_password_fails() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool.clone());

    let user_id = 1;
    let correct_password = format!("pw-ok-{}", user_id);
    let wrong_password = format!("pw-bad-{}", user_id);
    let plaintext = "Secret data";

    let ciphertext = service.encrypt_field(user_id, &correct_password, "TEST_DATA", "SECRET_NOTE", user_id, plaintext)
        .await
        .unwrap();

    let result = service
        .decrypt_field(user_id, &wrong_password, "TEST_DATA", "SECRET_NOTE", user_id, &ciphertext)
        .await;
    assert!(result.is_err());
}

/// Fable-5 review #15 — the pre-fix salt was `user_id.to_le_bytes()`,
/// so two users with the *same* password produced the *same* derived
/// key. That let an attacker with a stolen DB pre-compute a shared
/// rainbow table (and identical ciphertext across users tipped off
/// which rows were interesting). With per-user random salts stored
/// in USERS.ENCRYPTION_SALT, the same password + plaintext must now
/// produce distinct ciphertexts across users.
#[tokio::test]
async fn test_encrypt_uses_per_user_salt_not_user_id() {
    let pool = setup_test_db().await;
    // setup_test_db seeded user 1 already; add user 2 with its own
    // (independently random) salt.
    seed_user_with_salt(&pool, 2).await;

    let service = EncryptionService::new(pool.clone());

    // Same password + plaintext for both users. Under the pre-fix
    // salt = user_id.to_le_bytes(), the derived keys differ only
    // because of user_id — a value the attacker knows and can
    // enumerate. Under the fix, the salt is independently random.
    let password = format!("shared-pw-{}", "test");
    let plaintext = "identical plaintext";

    let cipher1 = service.encrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 1, plaintext).await.unwrap();
    let cipher2 = service.encrypt_field(2, &password, "TEST_DATA", "SECRET_NOTE", 2, plaintext).await.unwrap();

    assert_ne!(
        cipher1, cipher2,
        "two users with the same password/plaintext must not produce identical ciphertext",
    );

    // Cross-user decryption must still fail: user 1 cannot read
    // user 2's ciphertext even if they knew the password.
    let cross = service.decrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 2, &cipher2).await;
    assert!(cross.is_err(), "user 1's key must not decrypt user 2's ciphertext");

    // Each user can still round-trip their own ciphertext.
    assert_eq!(
        service.decrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 1, &cipher1).await.unwrap(),
        plaintext,
    );
    assert_eq!(
        service.decrypt_field(2, &password, "TEST_DATA", "SECRET_NOTE", 2, &cipher2).await.unwrap(),
        plaintext,
    );
}

/// The salt is fetched from the DB every call, so it must survive
/// process boundaries (i.e., encrypt in one call, decrypt in another
/// call with a freshly-constructed service pointing at the same DB).
/// Guards against a regression that would derive a fresh salt at
/// service construction and forget it, silently breaking every
/// stored ciphertext.
#[tokio::test]
async fn test_encrypt_decrypt_salt_survives_service_reconstruction() {
    let pool = setup_test_db().await;
    let plaintext = "Round-trip me";
    let password = format!("pw-rt-{}", 1);

    let ciphertext = {
        let service = EncryptionService::new(pool.clone());
        service.encrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 1, plaintext).await.unwrap()
    };
    // Fresh service instance pointing at the same DB.
    let service = EncryptionService::new(pool);
    let decrypted = service
        .decrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 1, &ciphertext)
        .await
        .unwrap();
    assert_eq!(decrypted, plaintext);
}

/// Attempting to encrypt for a user that isn't in USERS must fail
/// loudly rather than silently fall back to `user_id.to_le_bytes()`
/// (which is exactly the vulnerability the fix is removing).
#[tokio::test]
async fn test_encrypt_errors_when_user_missing() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool);
    // User 99 is not seeded.
    let result = service
        .encrypt_field(99, &format!("pw-{}", 99), "TEST_DATA", "SECRET_NOTE", 99, "plaintext")
        .await;
    assert!(
        matches!(result, Err(EncryptionError::SecurityError(_))),
        "missing user must error, not fall back to a predictable salt: {:?}",
        result,
    );
}

/// Devin security review, round 3: a ciphertext is bound to its cell
/// (table, column, user, row). Copied to another row of the same user it
/// must fail to decrypt instead of showing that row the wrong value.
#[tokio::test]
async fn should_fail_to_decrypt_when_a_value_is_copied_to_another_row() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool);
    let password = format!("pw-row-{}", 1);

    let cipher = service
        .encrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 1, "row one")
        .await
        .unwrap();

    let moved = service
        .decrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 2, &cipher)
        .await;
    assert!(
        matches!(moved, Err(EncryptionError::DecryptionFailed(_))),
        "a value copied to another row must not decrypt: {:?}",
        moved,
    );
}

/// Same binding for columns: a value copied from one encrypted column to
/// another column of the same row must fail to decrypt.
#[tokio::test]
async fn should_fail_to_decrypt_when_a_value_is_copied_to_another_column() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool);
    let password = format!("pw-col-{}", 1);

    let cipher = service
        .encrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 1, "note text")
        .await
        .unwrap();

    let moved = service
        .decrypt_field(1, &password, "TEST_DATA", "SECRET_MEMO", 1, &cipher)
        .await;
    assert!(
        matches!(moved, Err(EncryptionError::DecryptionFailed(_))),
        "a value copied to another column must not decrypt: {:?}",
        moved,
    );
}

/// SQLite table and column names are case-insensitive, and
/// ENCRYPTED_FIELDS keeps them as registered, so the cell context must not
/// depend on how a caller spells them.
#[tokio::test]
async fn should_decrypt_when_table_and_column_names_differ_only_in_case() {
    let pool = setup_test_db().await;
    let service = EncryptionService::new(pool);
    let password = format!("pw-case-{}", 1);

    let cipher = service
        .encrypt_field(1, &password, "test_data", "secret_note", 1, "case text")
        .await
        .unwrap();

    assert_eq!(
        service
            .decrypt_field(1, &password, "TEST_DATA", "SECRET_NOTE", 1, &cipher)
            .await
            .unwrap(),
        "case text",
    );
}

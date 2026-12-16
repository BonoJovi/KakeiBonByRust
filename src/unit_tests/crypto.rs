use super::*;

/// Associated data for tests that are not about it.
const AAD: &[u8] = b"test cell";

fn get_test_key() -> [u8; 32] {
    [42u8; 32] // Test key
}

#[test]
fn test_encrypt_decrypt_basic() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "Hello, World!";

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_encrypt_produces_different_outputs() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "test message";

    let encrypted1 = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let encrypted2 = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");

    // Different nonces should produce different ciphertexts
    assert_ne!(encrypted1, encrypted2);

    // But both should decrypt to the same plaintext
    assert_eq!(crypto.decrypt(&encrypted1, AAD).unwrap(), plaintext);
    assert_eq!(crypto.decrypt(&encrypted2, AAD).unwrap(), plaintext);
}

#[test]
fn test_empty_string() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "";

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_long_string() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "a".repeat(10000);

    let encrypted = crypto.encrypt(&plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_unicode_text() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "日本語テスト 🎉";

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_special_characters() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "!@#$%^&*()_+-=[]{}|;':\",./<>?";

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_newlines_and_whitespace() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "Line 1\nLine 2\r\nLine 3\tTabbed";

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_different_keys_produce_different_results() {
    let key1 = [1u8; 32];
    let key2 = [2u8; 32];
    let crypto1 = Crypto::new(key1);
    let crypto2 = Crypto::new(key2);
    let plaintext = "test message";

    let encrypted1 = crypto1.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let encrypted2 = crypto2.encrypt(plaintext, AAD).expect("Failed to encrypt");

    assert_ne!(encrypted1, encrypted2);
}

#[test]
fn test_wrong_key_fails_decryption() {
    let key1 = [1u8; 32];
    let key2 = [2u8; 32];
    let crypto1 = Crypto::new(key1);
    let crypto2 = Crypto::new(key2);
    let plaintext = "test message";

    let encrypted = crypto1.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let result = crypto2.decrypt(&encrypted, AAD);

    assert!(result.is_err());
}

#[test]
fn test_corrupted_ciphertext() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "test message";

    let mut encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    
    // Corrupt the ciphertext
    if let Some(last_char) = encrypted.pop() {
        encrypted.push(if last_char == 'A' { 'B' } else { 'A' });
    }

    let result = crypto.decrypt(&encrypted, AAD);
    assert!(result.is_err());
}

#[test]
fn test_invalid_base64() {
    let crypto = Crypto::new(get_test_key());
    let invalid = "not valid base64!!!";

    let result = crypto.decrypt(invalid, AAD);
    assert!(result.is_err());
}

#[test]
fn test_too_short_ciphertext() {
    let crypto = Crypto::new(get_test_key());
    // Base64 encoded data that's too short (less than 12 bytes when decoded)
    let short = general_purpose::STANDARD.encode(b"short");

    let result = crypto.decrypt(&short, AAD);
    assert!(result.is_err());
}

#[test]
fn test_numeric_strings() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "1234567890";

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_json_like_string() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = r#"{"name":"John","age":30}"#;

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

#[test]
fn test_sql_like_string() {
    let crypto = Crypto::new(get_test_key());
    let plaintext = "SELECT * FROM users WHERE id = 1";

    let encrypted = crypto.encrypt(plaintext, AAD).expect("Failed to encrypt");
    let decrypted = crypto.decrypt(&encrypted, AAD).expect("Failed to decrypt");

    assert_eq!(plaintext, decrypted);
}

/// Devin security review, round 3: the associated data is authenticated,
/// so a ciphertext only decrypts with the bytes it was encrypted with.
#[test]
fn should_fail_to_decrypt_when_the_associated_data_differs() {
    let crypto = Crypto::new(get_test_key());
    let encrypted = crypto
        .encrypt("secret", b"TABLE\0COLUMN\01\01")
        .expect("Failed to encrypt");

    assert_eq!(
        crypto.decrypt(&encrypted, b"TABLE\0COLUMN\01\01").unwrap(),
        "secret"
    );
    assert!(crypto.decrypt(&encrypted, b"TABLE\0COLUMN\01\02").is_err());
    assert!(crypto.decrypt(&encrypted, b"").is_err());
}

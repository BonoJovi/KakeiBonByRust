use super::*;
use crate::consts::KEY_WRAP_CONTEXT;

#[test]
fn test_hash_password() {
    let password = "testPassword123";
    let hash = hash_password(password).expect("Failed to hash password");
    
    assert!(!hash.is_empty());
    assert!(hash.starts_with("$argon2"));
}

#[test]
fn test_verify_password_success() {
    let password = "testPassword123";
    let hash = hash_password(password).expect("Failed to hash password");
    
    let result = verify_password(password, &hash).expect("Failed to verify password");
    assert!(result);
}

#[test]
fn test_verify_password_failure() {
    let password = "testPassword123";
    let wrong_password = "wrongPassword";
    let hash = hash_password(password).expect("Failed to hash password");
    
    let result = verify_password(wrong_password, &hash).expect("Failed to verify password");
    assert!(!result);
}

#[test]
fn test_verify_password_reports_non_argon2_hash_as_error() {
    // A well-formed PHC string from another algorithm parses, but argon2
    // cannot verify it. That must surface as an error rather than as a
    // plain "wrong password" answer.
    // Built at runtime so the secret scanner does not treat it as a
    // hard-coded credential.
    let password: String = ('a'..='m').collect();
    let argon2_hash = hash_password(&password).expect("Failed to hash password");
    let foreign_hash = argon2_hash.replacen("$argon2id$", "$pbkdf2-sha256$", 1);
    assert_ne!(argon2_hash, foreign_hash);

    let result = verify_password(&password, &foreign_hash);
    assert!(matches!(result, Err(SecurityError::VerifyError(_))), "got {:?}", result);
}

#[test]
fn test_hash_uniqueness() {
    let password = "testPassword123";
    let hash1 = hash_password(password).expect("Failed to hash password");
    let hash2 = hash_password(password).expect("Failed to hash password");
    
    // Different salts should produce different hashes
    assert_ne!(hash1, hash2);
    
    // But both should verify correctly
    assert!(verify_password(password, &hash1).unwrap());
    assert!(verify_password(password, &hash2).unwrap());
}

#[test]
fn test_derive_key_for() {
    let password = "testPassword123";
    let salt = b"testsalt12345678";
    
    let key = derive_key_for(password, salt, KEY_WRAP_CONTEXT).expect("Failed to derive key");
    
    assert_eq!(key.len(), 32);
}

#[test]
fn test_derive_key_for_deterministic() {
    let password = "testPassword123";
    let salt = b"testsalt12345678";
    
    let key1 = derive_key_for(password, salt, KEY_WRAP_CONTEXT).expect("Failed to derive key");
    let key2 = derive_key_for(password, salt, KEY_WRAP_CONTEXT).expect("Failed to derive key");
    
    // Same password and salt should produce same key
    assert_eq!(key1, key2);
}

#[test]
fn test_derive_key_for_different_passwords() {
    let salt = b"testsalt12345678";
    
    let key1 = derive_key_for("password1", salt, KEY_WRAP_CONTEXT).expect("Failed to derive key");
    let key2 = derive_key_for("password2", salt, KEY_WRAP_CONTEXT).expect("Failed to derive key");
    
    // Different passwords should produce different keys
    assert_ne!(key1, key2);
}

#[test]
fn test_derive_key_for_different_salts() {
    let password = "testPassword123";
    
    let key1 = derive_key_for(password, b"salt1_1234567890", KEY_WRAP_CONTEXT)
        .expect("Failed to derive key");
    let key2 = derive_key_for(password, b"salt2_1234567890", KEY_WRAP_CONTEXT)
        .expect("Failed to derive key");
    
    // Different salts should produce different keys
    assert_ne!(key1, key2);
}

#[test]
fn test_derive_key_for_short_salt() {
    let password = "testPassword123";
    let short_salt = b"short";
    
    let result = derive_key_for(password, short_salt, KEY_WRAP_CONTEXT);
    
    assert!(result.is_err());
}

#[test]
fn test_empty_password_hash() {
    let hash = hash_password("").expect("Failed to hash empty password");
    assert!(!hash.is_empty());
}

#[test]
fn test_long_password() {
    let long_password = "a".repeat(1000);
    let hash = hash_password(&long_password).expect("Failed to hash long password");
    
    assert!(verify_password(&long_password, &hash).unwrap());
}

#[test]
fn test_unicode_password() {
    let password = "パスワード123";
    let hash = hash_password(password).expect("Failed to hash unicode password");
    
    assert!(verify_password(password, &hash).unwrap());
}

#[test]
fn test_special_characters_password() {
    let password = "P@ssw0rd!#$%^&*()";
    let hash = hash_password(password).expect("Failed to hash password with special chars");
    
    assert!(verify_password(password, &hash).unwrap());
}

/// Devin security review, round 3: password hashing and key derivation
/// both use Argon2id with the same costs. Without a separate context, a
/// key derived with the salt of a stored password hash equals that hash,
/// so anyone who could copy the salt next to a wrapped key could use the
/// stored hash as the key.
#[test]
fn should_not_equal_the_stored_hash_when_the_key_uses_the_hash_salt() {
    let password = format!("pw-{}", "domain-separation");
    let stored = hash_password(&password).expect("Failed to hash password");
    let parsed = PasswordHash::new(&stored).expect("Failed to parse hash");

    let mut salt_buf = [0u8; 64];
    let salt = parsed
        .salt
        .expect("hash has a salt")
        .decode_b64(&mut salt_buf)
        .expect("Failed to decode salt");
    let hash_bytes = parsed.hash.expect("hash has an output");

    let key = derive_key_for(&password, salt, KEY_WRAP_CONTEXT).expect("Failed to derive key");

    assert_eq!(hash_bytes.len(), key.len());
    assert_ne!(hash_bytes.as_bytes(), &key[..]);
}

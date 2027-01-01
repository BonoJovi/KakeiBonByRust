//! Keys for the per-user encrypted databases.
//!
//! Each user's database file is encrypted with its own random key. That
//! key is never stored as it is:
//!
//! - it is wrapped with the user's password (AES-256-GCM under an Argon2id
//!   key), so only that user can open their file at login, and
//! - a second copy is sealed with the administrator's public key, so the
//!   administrator can set a new password for a user who forgot theirs.
//!
//! The administrator's secret key is itself wrapped twice: with the
//! administrator's password and with a recovery code shown once at setup.
//! Nothing here touches the database; callers store the results.

use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm,
};
use argon2::password_hash::rand_core::{OsRng, RngCore};
use base64::{engine::general_purpose, Engine as _};
use crypto_box::{PublicKey, SecretKey};
use zeroize::Zeroizing;
use crate::consts::{
    ADMIN_KEY_LEN, AES_GCM_NONCE_LEN, DATABASE_KEY_LEN, KEY_WRAP_CONTEXT, KEY_WRAP_SALT_LEN,
    RECOVERY_CODE_ALPHABET, RECOVERY_CODE_GROUP_COUNT, RECOVERY_CODE_GROUP_LEN,
    RECOVERY_CODE_SEPARATOR,
};
use crate::security::derive_key_for;
pub use crate::types::database_key::{AdminKeyPair, DatabaseKeyError, WrappedKey};

impl std::fmt::Display for DatabaseKeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DatabaseKeyError::WrongSecret => write!(f, "The password or key does not match"),
            DatabaseKeyError::Malformed(message) => write!(f, "Malformed key data: {}", message),
            DatabaseKeyError::Crypto(message) => write!(f, "Key error: {}", message),
        }
    }
}

impl std::error::Error for DatabaseKeyError {}

/// A new random key for one user's database file.
pub fn generate_database_key() -> Zeroizing<[u8; DATABASE_KEY_LEN]> {
    let mut key = Zeroizing::new(<[u8; DATABASE_KEY_LEN]>::default());
    OsRng.fill_bytes(key.as_mut());
    key
}

/// Associated data that ties a wrap to what it is for and whose it is.
/// See `KEY_PURPOSE_*` in consts.
pub fn key_wrap_aad(purpose: &str, user_id: i64) -> Vec<u8> {
    format!("{}:{}", purpose, user_id).into_bytes()
}

/// Wrap a 32-byte key with a password or recovery code.
pub fn wrap_key(
    key: &[u8; DATABASE_KEY_LEN],
    secret: &str,
    aad: &[u8],
) -> Result<WrappedKey, DatabaseKeyError> {
    // Fresh random salt and nonce for every wrap (rand's thread RNG is a
    // CSPRNG seeded from the OS, as in crypto.rs).
    let salt: [u8; KEY_WRAP_SALT_LEN] = rand::random();
    let cipher = wrapping_cipher(secret, &salt)?;

    let nonce_bytes: [u8; AES_GCM_NONCE_LEN] = rand::random();
    let encrypted = cipher
        .encrypt(&nonce_bytes.into(), Payload { msg: key.as_slice(), aad })
        .map_err(|e| DatabaseKeyError::Crypto(e.to_string()))?;

    let mut combined = Vec::with_capacity(AES_GCM_NONCE_LEN + encrypted.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&encrypted);
    Ok(WrappedKey {
        salt: general_purpose::STANDARD.encode(salt),
        ciphertext: general_purpose::STANDARD.encode(combined),
    })
}

/// Open a key wrapped by [`wrap_key`]. A wrong secret, a changed wrap or a
/// different `aad` all give [`DatabaseKeyError::WrongSecret`].
pub fn unwrap_key(
    wrapped: &WrappedKey,
    secret: &str,
    aad: &[u8],
) -> Result<Zeroizing<[u8; DATABASE_KEY_LEN]>, DatabaseKeyError> {
    let salt = decode_base64(&wrapped.salt)?;
    let combined = decode_base64(&wrapped.ciphertext)?;
    if combined.len() <= AES_GCM_NONCE_LEN {
        return Err(DatabaseKeyError::Malformed("wrapped key is too short".to_string()));
    }
    let (nonce_bytes, encrypted) = combined.split_at(AES_GCM_NONCE_LEN);
    let nonce: [u8; AES_GCM_NONCE_LEN] = nonce_bytes
        .try_into()
        .map_err(|_| DatabaseKeyError::Malformed("nonce has the wrong length".to_string()))?;

    let cipher = wrapping_cipher(secret, &salt)?;
    let plain = Zeroizing::new(
        cipher
            .decrypt(&nonce.into(), Payload { msg: encrypted, aad })
            .map_err(|_| DatabaseKeyError::WrongSecret)?,
    );
    to_key(&plain)
}

/// A new key pair for the administrator.
pub fn generate_admin_key_pair() -> AdminKeyPair {
    let secret = SecretKey::generate(&mut crypto_box::aead::OsRng);
    AdminKeyPair {
        public_key: secret.public_key().to_bytes(),
        secret_key: Zeroizing::new(secret.to_bytes()),
    }
}

/// Seal a copy of a database key with the administrator's public key.
/// Needs no secret, so it works while the administrator is logged out
/// (for example when a user is added at first setup). Returns Base64.
pub fn seal_for_admin(
    key: &[u8; DATABASE_KEY_LEN],
    admin_public_key: &[u8; ADMIN_KEY_LEN],
) -> Result<String, DatabaseKeyError> {
    let public_key = PublicKey::from_bytes(*admin_public_key);
    let sealed = public_key
        .seal(&mut crypto_box::aead::OsRng, key.as_slice())
        .map_err(|e| DatabaseKeyError::Crypto(e.to_string()))?;
    Ok(general_purpose::STANDARD.encode(sealed))
}

/// Open a copy sealed by [`seal_for_admin`].
pub fn open_as_admin(
    sealed: &str,
    admin_secret_key: &[u8; ADMIN_KEY_LEN],
) -> Result<Zeroizing<[u8; DATABASE_KEY_LEN]>, DatabaseKeyError> {
    let sealed = decode_base64(sealed)?;
    let secret_key = SecretKey::from_bytes(*admin_secret_key);
    let plain = Zeroizing::new(
        secret_key
            .unseal(&sealed)
            .map_err(|_| DatabaseKeyError::WrongSecret)?,
    );
    to_key(&plain)
}

/// Base64 of the administrator's public key, as stored.
pub fn encode_admin_public_key(public_key: &[u8; ADMIN_KEY_LEN]) -> String {
    general_purpose::STANDARD.encode(public_key)
}

/// The administrator's public key from its stored Base64.
pub fn decode_admin_public_key(encoded: &str) -> Result<[u8; ADMIN_KEY_LEN], DatabaseKeyError> {
    decode_base64(encoded)?
        .as_slice()
        .try_into()
        .map_err(|_| DatabaseKeyError::Malformed("public key has the wrong length".to_string()))
}

/// A new administrator recovery code, such as `7K2M-QX9D-...`: 6 groups of
/// 4 letters from [`RECOVERY_CODE_ALPHABET`], shown once for the
/// administrator to write down.
pub fn generate_recovery_code() -> Zeroizing<String> {
    let letter_count = RECOVERY_CODE_GROUP_COUNT * RECOVERY_CODE_GROUP_LEN;
    let mut code = Zeroizing::new(String::with_capacity(letter_count + RECOVERY_CODE_GROUP_COUNT));
    let mut random = Zeroizing::new(vec![0u8; letter_count]);
    OsRng.fill_bytes(random.as_mut_slice());
    for (index, byte) in random.iter().enumerate() {
        if index > 0 && index % RECOVERY_CODE_GROUP_LEN == 0 {
            code.push(RECOVERY_CODE_SEPARATOR);
        }
        // The alphabet has 32 letters, so the low 5 bits pick one evenly.
        let letter = RECOVERY_CODE_ALPHABET[usize::from(*byte) % RECOVERY_CODE_ALPHABET.len()];
        code.push(char::from(letter));
    }
    code
}

/// A recovery code as the administrator typed it, in the form it was
/// wrapped with: separators and spaces dropped, upper case, and the
/// letters Crockford base32 leaves out read as the digits they look like
/// (O as 0, I and L as 1).
pub fn normalize_recovery_code(typed: &str) -> Zeroizing<String> {
    let mut letters = Zeroizing::new(String::with_capacity(typed.len()));
    for character in typed.chars() {
        if character == RECOVERY_CODE_SEPARATOR || character.is_whitespace() {
            continue;
        }
        let upper = character.to_ascii_uppercase();
        letters.push(match upper {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        });
    }
    let mut code = Zeroizing::new(String::with_capacity(typed.len()));
    for (index, character) in letters.chars().enumerate() {
        if index > 0 && index % RECOVERY_CODE_GROUP_LEN == 0 {
            code.push(RECOVERY_CODE_SEPARATOR);
        }
        code.push(character);
    }
    code
}

fn wrapping_cipher(secret: &str, salt: &[u8]) -> Result<Aes256Gcm, DatabaseKeyError> {
    let key = Zeroizing::new(
        derive_key_for(secret, salt, KEY_WRAP_CONTEXT)
            .map_err(|e| DatabaseKeyError::Crypto(e.to_string()))?,
    );
    Ok(Aes256Gcm::new(&(*key).into()))
}

fn decode_base64(encoded: &str) -> Result<Vec<u8>, DatabaseKeyError> {
    general_purpose::STANDARD
        .decode(encoded)
        .map_err(|e| DatabaseKeyError::Malformed(e.to_string()))
}

fn to_key(bytes: &[u8]) -> Result<Zeroizing<[u8; DATABASE_KEY_LEN]>, DatabaseKeyError> {
    let key: [u8; DATABASE_KEY_LEN] = bytes
        .try_into()
        .map_err(|_| DatabaseKeyError::Malformed("key has the wrong length".to_string()))?;
    Ok(Zeroizing::new(key))
}

#[cfg(test)]
#[path = "unit_tests/database_key.rs"]
mod tests;

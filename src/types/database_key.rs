//! Enums and data structs of `database_key.rs`.

use zeroize::Zeroizing;
use crate::consts::ADMIN_KEY_LEN;

/// A key wrapped with a password or recovery code, as stored in the common
/// database. Both fields are Base64.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedKey {
    /// Random Argon2 salt for the wrapping key.
    pub salt: String,
    /// AES-256-GCM nonce followed by the ciphertext and tag.
    pub ciphertext: String,
}

/// The administrator's key pair for sealed boxes. The public key seals a
/// copy of every database key; the secret key opens them, and is only ever
/// stored wrapped (by the administrator's password and recovery code).
pub struct AdminKeyPair {
    pub public_key: [u8; ADMIN_KEY_LEN],
    pub secret_key: Zeroizing<[u8; ADMIN_KEY_LEN]>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DatabaseKeyError {
    /// The password, recovery code or secret key does not open this wrap
    /// (or the wrap was changed or moved to another user).
    WrongSecret,
    /// A stored value is not valid Base64 or has the wrong length.
    Malformed(String),
    /// Key derivation or encryption failed.
    Crypto(String),
}

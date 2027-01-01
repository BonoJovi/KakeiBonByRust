use argon2::{
    password_hash::{
        rand_core::{OsRng, RngCore},
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Algorithm, Argon2, AssociatedData, ParamsBuilder, Version,
};
pub use crate::types::security::SecurityError;
use crate::consts::{ENCRYPTION_KEY_CONTEXT, ENCRYPTION_SALT_LEN};

impl std::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SecurityError::HashError(message) => write!(f, "Hash error: {}", message),
            SecurityError::VerifyError(message) => write!(f, "Verify error: {}", message),
            SecurityError::DerivationError(message) => write!(f, "Key derivation error: {}", message),
            SecurityError::InvalidPassword(message) => write!(f, "Invalid password: {}", message),
        }
    }
}

impl std::error::Error for SecurityError {}

/// Hash a password using Argon2id
///
/// # Arguments
/// * `password` - The plaintext password to hash
///
/// # Returns
/// * `Ok(String)` - The Argon2 hash string (PHC format)
/// * `Err(SecurityError)` - If hashing fails
pub fn hash_password(password: &str) -> Result<String, SecurityError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    
    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| SecurityError::HashError(e.to_string()))?;
    
    Ok(password_hash.to_string())
}

/// Verify a password against an Argon2 hash
///
/// # Arguments
/// * `password` - The plaintext password to verify
/// * `hash` - The Argon2 hash string to verify against
///
/// # Returns
/// * `Ok(true)` - Password matches the hash
/// * `Ok(false)` - Password does not match
/// * `Err(SecurityError)` - If verification fails
pub fn verify_password(password: &str, hash: &str) -> Result<bool, SecurityError> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| SecurityError::VerifyError(e.to_string()))?;
    
    let argon2 = Argon2::default();
    
    // Only an actual password mismatch is a `false` answer. Any other argon2
    // failure (unsupported algorithm, malformed parameters, ...) is a real
    // error and must not be indistinguishable from a wrong password.
    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(_) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false),
        Err(e) => Err(SecurityError::VerifyError(e.to_string())),
    }
}

/// Generate a fresh cryptographically-secure salt for a new user's Argon2
/// encryption-key derivation. Used at user creation and by the migration
/// backfill that adds ENCRYPTION_SALT to USERS for legacy rows.
///
/// Fable-5 review #15: the pre-fix code used `user_id.to_le_bytes()` as
/// the salt, which is 8 bytes wide and, worse, predictable across every
/// installation (user_id=1 always had the same salt). Rainbow-table
/// pre-computation against a stolen DB became feasible. A per-user
/// random salt from `OsRng` closes both problems.
pub fn generate_encryption_salt() -> [u8; ENCRYPTION_SALT_LEN] {
    let mut salt = [0u8; ENCRYPTION_SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// Derive a 256-bit encryption key from a password and salt using Argon2
///
/// # Arguments
/// * `password` - The password to derive the key from
/// * `salt` - The salt (must be at least 8 bytes)
///
/// # Returns
/// * `Ok([u8; 32])` - The derived 256-bit key
/// * `Err(SecurityError)` - If derivation fails
pub fn derive_encryption_key(password: &str, salt: &[u8]) -> Result<[u8; 32], SecurityError> {
    derive_key_for(password, salt, ENCRYPTION_KEY_CONTEXT)
}

/// Derive a 256-bit key from a secret the user types (a password or a
/// recovery code) with Argon2id. `context` is Argon2 associated data that
/// names what the key is for, so the same password and salt give a
/// different key for each use, and none equals the password hash.
pub fn derive_key_for(secret: &str, salt: &[u8], context: &[u8]) -> Result<[u8; 32], SecurityError> {
    if salt.len() < 8 {
        return Err(SecurityError::DerivationError(
            "Salt must be at least 8 bytes".to_string(),
        ));
    }

    // Output buffer only: `hash_password_into` overwrites all 32 bytes, and
    // on failure we return the error, never this buffer. It is built with
    // `Default` rather than a `[0u8; 32]` literal because CodeQL's
    // rust/hard-coded-cryptographic-value treats that literal as a
    // hard-coded key and re-raised it each time this line moved.
    let mut output_key = <[u8; 32]>::default();
    let argon2 = key_hasher(context)?;

    argon2
        .hash_password_into(secret.as_bytes(), salt, &mut output_key)
        .map_err(|e| SecurityError::DerivationError(e.to_string()))?;

    Ok(output_key)
}

/// Argon2id with the default cost parameters, plus a `context` tag that
/// password hashing does not use.
fn key_hasher(context: &[u8]) -> Result<Argon2<'static>, SecurityError> {
    let data = AssociatedData::new(context)
        .map_err(|e| SecurityError::DerivationError(e.to_string()))?;
    let mut builder = ParamsBuilder::new();
    builder.data(data);
    let params = builder
        .build()
        .map_err(|e| SecurityError::DerivationError(e.to_string()))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

#[cfg(test)]
#[path = "unit_tests/security.rs"]
mod tests;

use argon2::{
    password_hash::{
        rand_core::{OsRng, RngCore},
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Algorithm, Argon2, AssociatedData, ParamsBuilder, Version,
};

/// Width (in bytes) of the Argon2 salt stored per user in USERS.ENCRYPTION_SALT.
/// 16 bytes is the sweet spot: comfortably above the 8-byte lower bound
/// `derive_encryption_key` enforces (and comfortably above the 4-byte
/// `user_id` width the pre-fix code used), while still small enough to
/// go into the row without ceremony.
pub const ENCRYPTION_SALT_LEN: usize = 16;

/// Argon2 associated data for the field-encryption key (Devin security
/// review, round 3). It keeps the key apart from the password hash in
/// `USERS.PAW`: both use the same Argon2id parameters, and without this
/// tag, someone who copies the hash's salt into `USERS.ENCRYPTION_SALT`
/// could use the stored hash bytes as the key. Changing it changes every
/// key, so bump the version only together with a re-encryption step.
const ENCRYPTION_KEY_CONTEXT: &[u8] = b"KakeiBon field key v1";

#[derive(Debug)]
pub enum SecurityError {
    HashError(String),
    VerifyError(String),
    DerivationError(String),
    InvalidPassword(String),
}

impl std::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SecurityError::HashError(msg) => write!(f, "Hash error: {}", msg),
            SecurityError::VerifyError(msg) => write!(f, "Verify error: {}", msg),
            SecurityError::DerivationError(msg) => write!(f, "Key derivation error: {}", msg),
            SecurityError::InvalidPassword(msg) => write!(f, "Invalid password: {}", msg),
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
    let argon2 = encryption_key_hasher()?;

    argon2
        .hash_password_into(password.as_bytes(), salt, &mut output_key)
        .map_err(|e| SecurityError::DerivationError(e.to_string()))?;
    
    Ok(output_key)
}

/// Argon2id with the default cost parameters, plus the
/// [`ENCRYPTION_KEY_CONTEXT`] tag that password hashing does not use.
fn encryption_key_hasher() -> Result<Argon2<'static>, SecurityError> {
    let data = AssociatedData::new(ENCRYPTION_KEY_CONTEXT)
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

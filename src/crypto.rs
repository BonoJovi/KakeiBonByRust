use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm,
};
use base64::{engine::general_purpose, Engine as _};
use rand;

#[derive(Debug)]
pub enum CryptoError {
    EncryptionError(String),
    DecryptionError(String),
    EncodingError(String),
}

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CryptoError::EncryptionError(msg) => write!(f, "Encryption error: {}", msg),
            CryptoError::DecryptionError(msg) => write!(f, "Decryption error: {}", msg),
            CryptoError::EncodingError(msg) => write!(f, "Encoding error: {}", msg),
        }
    }
}

impl std::error::Error for CryptoError {}

/// AES-256-GCM encryption/decryption handler
pub struct Crypto {
    cipher: Aes256Gcm,
}

impl Crypto {
    /// Create a new Crypto instance with a 256-bit key
    ///
    /// # Arguments
    /// * `key` - A 32-byte (256-bit) encryption key
    pub fn new(key: [u8; 32]) -> Self {
        let cipher = Aes256Gcm::new(&key.into());
        Self { cipher }
    }

    /// Encrypt plaintext and return Base64-encoded ciphertext with nonce
    ///
    /// Format: Base64(nonce || ciphertext)
    ///
    /// `aad` is authenticated but not stored: decryption must pass the same
    /// bytes, so a ciphertext copied to another place fails to decrypt.
    ///
    /// # Arguments
    /// * `plaintext` - The text to encrypt
    /// * `aad` - Associated data that names where the value belongs
    ///
    /// # Returns
    /// * `Ok(String)` - Base64-encoded encrypted data
    /// * `Err(CryptoError)` - If encryption fails
    pub fn encrypt(&self, plaintext: &str, aad: &[u8]) -> Result<String, CryptoError> {
        // Generate random 96-bit nonce
        let nonce_bytes: [u8; 12] = rand::random();
        let nonce = nonce_bytes.into();

        // Encrypt
        let ciphertext = self
            .cipher
            .encrypt(&nonce, Payload { msg: plaintext.as_bytes(), aad })
            .map_err(|e| CryptoError::EncryptionError(e.to_string()))?;

        // Combine nonce + ciphertext
        let mut combined = Vec::with_capacity(12 + ciphertext.len());
        combined.extend_from_slice(&nonce_bytes);
        combined.extend_from_slice(&ciphertext);

        // Encode to Base64
        Ok(general_purpose::STANDARD.encode(&combined))
    }

    /// Decrypt Base64-encoded ciphertext
    ///
    /// # Arguments
    /// * `encoded` - Base64-encoded encrypted data (nonce || ciphertext)
    /// * `aad` - The associated data given to [`Crypto::encrypt`]
    ///
    /// # Returns
    /// * `Ok(String)` - Decrypted plaintext
    /// * `Err(CryptoError)` - If decryption fails
    pub fn decrypt(&self, encoded: &str, aad: &[u8]) -> Result<String, CryptoError> {
        // Decode from Base64
        let combined = general_purpose::STANDARD
            .decode(encoded)
            .map_err(|e| CryptoError::EncodingError(e.to_string()))?;

        if combined.len() < 12 {
            return Err(CryptoError::DecryptionError(
                "Invalid ciphertext: too short".to_string(),
            ));
        }

        // Split nonce and ciphertext
        let (nonce_bytes, ciphertext) = combined.split_at(12);
        let nonce: [u8; 12] = nonce_bytes.try_into()
            .map_err(|_| CryptoError::DecryptionError("Invalid nonce size".to_string()))?;
        let nonce = nonce.into();

        // Decrypt
        let plaintext_bytes = self
            .cipher
            .decrypt(&nonce, Payload { msg: ciphertext, aad })
            .map_err(|e| CryptoError::DecryptionError(e.to_string()))?;

        // Convert to UTF-8 string
        String::from_utf8(plaintext_bytes)
            .map_err(|e| CryptoError::DecryptionError(format!("Invalid UTF-8: {}", e)))
    }
}

#[cfg(test)]
#[path = "unit_tests/crypto.rs"]
mod tests;

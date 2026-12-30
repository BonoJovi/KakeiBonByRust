//! Enums and data structs of `crypto.rs`.

#[derive(Debug)]
pub enum CryptoError {
    EncryptionError(String),
    DecryptionError(String),
    EncodingError(String),
}

//! Error types for security operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecurityError {
    #[error("Decryption failed: invalid ciphertext or key")]
    DecryptionFailed,

    #[error("Encryption error: {0}")]
    EncryptionFailed(String),

    #[error("Key not found: {0}")]
    KeyNotFound(String),

    #[error("Invalid key format: {0}")]
    InvalidKeyFormat(String),

    #[error("Key rotation required: last used {days_since_use} days ago (max allowed: {max_days})")]
    KeyRotationRequired { days_since_use: i64, max_days: i32 },

    #[error("Authentication failed for credential: {0}")]
    AuthenticationFailed(String),

    #[error("Permission denied to access credential: {0}")]
    PermissionDenied(String),

    #[error("Vault locked")]
    VaultLocked,

    #[error("Vault already unlocked")]
    AlreadyUnlocked,

    #[error("Invalid ciphertext: corrupted or tampered")]
    InvalidCiphertext,

    #[error("Hash mismatch: data integrity check failed")]
    IntegrityCheckFailed,

    #[error("Master key required but not set")]
    MasterKeyRequired,

    #[error("Key derivation failed: {0}")]
    KeyDerivationFailed(String),

    #[error("Random generation failed: {0}")]
    RandomGenerationFailed(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<aes_gcm::Error> for SecurityError {
    fn from(_err: aes_gcm::Error) -> Self {
        SecurityError::DecryptionFailed
    }
}

impl From<uuid::Error> for SecurityError {
    fn from(err: uuid::Error) -> Self {
        SecurityError::Internal(format!("UUID error: {}", err))
    }
}

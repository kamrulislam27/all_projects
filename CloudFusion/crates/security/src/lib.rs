//! Security module for CloudFusion - Encryption and credential management.

pub mod error;
pub mod encryption;
pub mod vault;
pub mod keys;
pub mod types;

pub use error::SecurityError;
pub use encryption::{encrypt_data, decrypt_data, AES256GCM_ENCRYPTION_ALGORITHM};
pub use vault::{CredentialVault, CredentialEntry};
pub use keys::{KeyManager, KeyStore, EncryptionKey};
pub use types::{EncryptionConfig, EncryptedData, CredentialType};

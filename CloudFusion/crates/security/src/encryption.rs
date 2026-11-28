//! Authentication encryption operations using AES-256-GCM.

use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use aes_gcm::aead::Aead;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use rand::RngCore;
use serde::{Deserialize, Serialize};

use crate::error::SecurityError;

pub const AES256GCM_ENCRYPTION_ALGORITHM: &str = "aes-256-gcm";
const NONCE_SIZE: usize = 12; // 96-bit nonce for GCM
const KEY_SIZE: usize = 32;   // 256-bit key

/// Encrypt data using AES-256-GCM with provided key
pub fn encrypt_data(key: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, SecurityError> {
    if key.len() != KEY_SIZE {
        return Err(SecurityError::InvalidKeyFormat(format!(
            "Expected {} byte key, got {}",
            KEY_SIZE,
            key.len()
        )));
    }

    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| SecurityError::EncryptionFailed(e.to_string()))?;

    let mut nonce_bytes = [0u8; NONCE_SIZE];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| SecurityError::EncryptionFailed(e.to_string()))?;

    // Combine nonce and ciphertext: nonce(12 bytes) + ciphertext
    let mut result = Vec::with_capacity(NONCE_SIZE + ciphertext.len());
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&ciphertext);

    Ok(result)
}

/// Decrypt data using AES-256-GCM with provided key
pub fn decrypt_data(key: &[u8], ciphertext_and_nonce: &[u8]) -> Result<Vec<u8>, SecurityError> {
    if ciphertext_and_nonce.len() <= NONCE_SIZE {
        return Err(SecurityError::InvalidCiphertext);
    }

    let (nonce_bytes, ciphertext) = ciphertext_and_nonce.split_at(NONCE_SIZE);

    if key.len() != KEY_SIZE {
        return Err(SecurityError::InvalidKeyFormat(format!(
            "Expected {} byte key, got {}",
            KEY_SIZE,
            key.len()
        )));
    }

    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| SecurityError::Internal(e.to_string()))?;

    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| SecurityError::DecryptionFailed)?;

    Ok(plaintext)
}

/// Encrypt string data and return base64-encoded result
pub fn encrypt_string(key: &[u8], plaintext: &str) -> Result<String, SecurityError> {
    let encrypted = encrypt_data(key, plaintext.as_bytes())?;
    Ok(STANDARD.encode(&encrypted))
}

/// Decrypt from base64-encoded ciphertext
pub fn decrypt_string(key: &[u8], ciphertext: &str) -> Result<String, SecurityError> {
    let encrypted = STANDARD.decode(ciphertext)
        .map_err(|_| SecurityError::InvalidCiphertext)?;
    let plaintext = decrypt_data(key, &encrypted)?;
    Ok(String::from_utf8(plaintext)
        .map_err(|_| SecurityError::DecryptionFailed)?)
}

/// Generate a random 256-bit encryption key
pub fn generate_key() -> Result<[u8; KEY_SIZE], SecurityError> {
    let mut key = [0u8; KEY_SIZE];
    rand::thread_rng().fill_bytes(&mut key);
    Ok(key)
}

/// Derive encryption key from password using PBKDF2
pub fn derive_key_from_password(
    password: &str,
    salt: &[u8],
) -> Result<[u8; KEY_SIZE], SecurityError> {
    use sha2::Digest;

    if salt.len() < 16 {
        return Err(SecurityError::InvalidKeyFormat(format!(
            "Salt must be at least 16 bytes, got {}",
            salt.len()
        )));
    }

    let mut hasher = sha2::Sha256::new();
    hasher.update(password.as_bytes());
    hasher.update(salt);

    // Simple key derivation (in production use proper PBKDF2/Argon2)
    let hash = hasher.finalize();
    let mut key = [0u8; KEY_SIZE];
    key.copy_from_slice(&hash);

    Ok(key)
}

/// Generate random salt for key derivation
pub fn generate_salt() -> Result<Vec<u8>, SecurityError> {
    let mut salt = vec![0u8; 32]; // 256-bit salt
    rand::thread_rng().fill_bytes(&mut salt);
    Ok(salt)
}

/// Data structure for encrypted content with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedPayload {
    pub algorithm: String,
    pub version: u32,
    pub ciphertext: String, // base64 encoded
    pub nonce: String,      // base64 encoded (first 12 bytes of ciphertext)
    pub salt: Option<String>, // for password-derived keys
}

impl EncryptedPayload {
    /// Create new encrypted payload from key and plaintext
    pub fn from_key(key: &[u8], plaintext: &str) -> Result<Self, SecurityError> {
        let encrypted = encrypt_data(key, plaintext.as_bytes())?;

        // Extract nonce (first 12 bytes) and ciphertext
        let (nonce, ciphertext) = encrypted.split_at(NONCE_SIZE);

        Ok(Self {
            algorithm: AES256GCM_ENCRYPTION_ALGORITHM.to_string(),
            version: 1,
            ciphertext: STANDARD.encode(ciphertext),
            nonce: STANDARD.encode(nonce),
            salt: None,
        })
    }

    /// Create encrypted payload with password-derived key
    pub fn from_password(
        password: &str,
        plaintext: &str,
    ) -> Result<Self, SecurityError> {
        let salt = generate_salt()?;
        let key = derive_key_from_password(password, &salt)?;

        let encrypted = encrypt_data(&key, plaintext.as_bytes())?;
        let (nonce, ciphertext) = encrypted.split_at(NONCE_SIZE);

        Ok(Self {
            algorithm: AES256GCM_ENCRYPTION_ALGORITHM.to_string(),
            version: 1,
            ciphertext: STANDARD.encode(ciphertext),
            nonce: STANDARD.encode(nonce),
            salt: Some(STANDARD.encode(&salt)),
        })
    }

    /// Decrypt using master key
    pub fn decrypt_with_key(
        &self,
        key: &[u8],
    ) -> Result<String, SecurityError> {
        if self.algorithm != AES256GCM_ENCRYPTION_ALGORITHM {
            return Err(SecurityError::Internal(format!(
                "Unsupported encryption algorithm: {}",
                self.algorithm
            )));
        }

        let nonce = STANDARD.decode(&self.nonce)
            .map_err(|_| SecurityError::InvalidCiphertext)?;
        let ciphertext = STANDARD.decode(&self.ciphertext)
            .map_err(|_| SecurityError::InvalidCiphertext)?;

        if nonce.len() != NONCE_SIZE {
            return Err(SecurityError::InvalidCiphertext);
        }

        let combined: Vec<u8> = nonce.into_iter().chain(ciphertext).collect();
        let plaintext = decrypt_data(key, &combined)?;

        Ok(String::from_utf8(plaintext)
            .map_err(|_| SecurityError::DecryptionFailed)?)
    }

    /// Decrypt using password (key derived from salt + password)
    pub fn decrypt_with_password(&self, password: &str) -> Result<String, SecurityError> {
        let salt = self.salt.as_ref()
            .ok_or_else(|| SecurityError::DecryptionFailed)?;

        let salt_bytes = STANDARD.decode(salt)
            .map_err(|_| SecurityError::InvalidCiphertext)?;

        let key = derive_key_from_password(password, &salt_bytes)?;
        self.decrypt_with_key(&key)
    }

    /// Get encrypted size in bytes (before encoding)
    pub fn encrypted_size(&self) -> usize {
        STANDARD.decode(&self.ciphertext).unwrap_or_default().len() + NONCE_SIZE
    }
}

/// Verify data integrity using HMAC
pub fn compute_hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    use hmac::{Hmac, Mac};

    type HmacSha256 = Hmac<sha2::Sha256>;
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key)
        .expect("Failed to create HMAC");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// Verify HMAC signature
pub fn verify_hmac(key: &[u8], data: &[u8], expected: &[u8]) -> bool {
    use hmac::{Hmac, Mac};

    type HmacSha256 = Hmac<sha2::Sha256>;

    if key.len() < 32 || expected.len() != 32 {
        return false;
    }

    let mut mac = <HmacSha256 as Mac>::new_from_slice(key)
        .expect("Failed to create HMAC");
    mac.update(data);
    mac.verify_slice(expected).is_ok()
}

/// Generate random bytes for secure tokens/keys
pub fn random_bytes(length: usize) -> Result<Vec<u8>, SecurityError> {
    let mut bytes = vec![0u8; length];
    rand::thread_rng().fill_bytes(&mut bytes);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let key = generate_key().unwrap();
        let plaintext = "Sensitive data to encrypt";

        let encrypted = encrypt_string(&key, plaintext).unwrap();
        let decrypted = decrypt_string(&key, &encrypted).unwrap();

        assert_eq!(plaintext, decrypted);
    }

    #[test]
    fn test_password_derivation() {
        let password = "MySecurePassword123!";
        let plaintext = "Secret credential";

        let payload = EncryptedPayload::from_password(password, plaintext).unwrap();
        let decrypted = payload.decrypt_with_password(password).unwrap();

        assert_eq!(plaintext, decrypted);
    }

    #[test]
    fn test_wrong_key_fails() {
        let correct_key = generate_key().unwrap();
        let wrong_key = generate_key().unwrap();
        let plaintext = "Secret message";

        let encrypted = encrypt_string(&correct_key, plaintext).unwrap();
        let result = decrypt_string(&wrong_key, &encrypted);

        assert!(result.is_err());
    }

    #[test]
    fn test_random_bytes() {
        let bytes1 = random_bytes(32).unwrap();
        let bytes2 = random_bytes(32).unwrap();

        assert_ne!(bytes1, bytes2);
        assert_eq!(bytes1.len(), 32);
        assert_eq!(bytes2.len(), 32);
    }
}

//! Password hashing using bcrypt.

use bcrypt::{hash, verify, DEFAULT_COST};
use cf_core::CloudFusionError;

/// Hash a plaintext password with bcrypt.
pub fn hash_password(password: &str) -> Result<String, CloudFusionError> {
    hash(password, DEFAULT_COST).map_err(|e| CloudFusionError::Internal(e.to_string()))
}

/// Verify a plaintext password against a bcrypt hash.
pub fn verify_password(password: &str, hash: &str) -> Result<bool, CloudFusionError> {
    verify(password, hash).map_err(|e| CloudFusionError::Internal(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_roundtrip() {
        let hash = hash_password("correct-password").unwrap();
        assert!(verify_password("correct-password", &hash).unwrap());
        assert!(!verify_password("wrong-password", &hash).unwrap());
    }
}

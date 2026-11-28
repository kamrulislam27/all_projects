//! Common types used across security module.

use serde::{Deserialize, Serialize};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Configuration for encryption settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionConfig {
    pub algorithm: String,
    pub key_rotation_days: u32,
    pub require_encryption_at_rest: bool,
    pub enable_audit_logging: bool,
}

impl Default for EncryptionConfig {
    fn default() -> Self {
        Self {
            algorithm: "aes-256-gcm".to_string(),
            key_rotation_days: 90,
            require_encryption_at_rest: true,
            enable_audit_logging: true,
        }
    }
}

/// Type of credential being stored (from vault)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CredentialType {
    CloudProvider,
    Database,
    Service,
    Custom(String),
}

impl std::fmt::Display for CredentialType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CredentialType::CloudProvider => write!(f, "cloud_provider"),
            CredentialType::Database => write!(f, "database"),
            CredentialType::Service => write!(f, "service"),
            CredentialType::Custom(t) => write!(f, "{}", t),
        }
    }
}

/// Encrypted data wrapper with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedData {
    pub algorithm: String,
    pub version: u32,
    pub nonce: String, // base64 encoded
    pub ciphertext: String, // base64 encoded
    pub checksum: Option<String>, // HMAC of original data
}

impl EncryptedData {
    /// Create new encrypted data wrapper
    pub fn new(algorithm: String, version: u32) -> Self {
        Self {
            algorithm,
            version,
            nonce: String::new(),
            ciphertext: String::new(),
            checksum: None,
        }
    }

    /// Set encryption parameters after encryption
    pub fn with_encryption(
        mut self,
        nonce: Vec<u8>,
        ciphertext: Vec<u8>,
    ) -> Self {
        self.nonce = STANDARD.encode(&nonce);
        self.ciphertext = STANDARD.encode(&ciphertext);
        self
    }

    /// Set checksum for integrity verification
    pub fn with_checksum(mut self, checksum: String) -> Self {
        self.checksum = Some(checksum);
        self
    }

    /// Get nonce bytes
    pub fn nonce_bytes(&self) -> Option<Vec<u8>> {
        STANDARD.decode(&self.nonce).ok()
    }

    /// Get ciphertext bytes
    pub fn ciphertext_bytes(&self) -> Option<Vec<u8>> {
        STANDARD.decode(&self.ciphertext).ok()
    }

    /// Check if checksum is present
    pub fn has_checksum(&self) -> bool {
        self.checksum.is_some()
    }
}

/// Audit log entry for security events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAuditLog {
    pub id: Uuid,
    pub event_type: String,
    pub user_id: Option<Uuid>,
    pub resource_id: Option<Uuid>,
    pub resource_type: String,
    pub action: String,
    pub result: AuditResult,
    pub details: serde_json::Value,
    pub timestamp: DateTime<Utc>,
    pub ip_address: Option<String>,
}

/// Result of a security audit event
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditResult {
    Success,
    Failure(String),
    Denied,
    Warning,
}

impl std::fmt::Display for AuditResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditResult::Success => write!(f, "success"),
            AuditResult::Failure(e) => write!(f, "failure: {}", e),
            AuditResult::Denied => write!(f, "denied"),
            AuditResult::Warning => write!(f, "warning"),
        }
    }
}

impl SecurityAuditLog {
    /// Create new audit log entry
    pub fn new(
        event_type: String,
        action: String,
        resource_id: Uuid,
        resource_type: String,
        user_id: Option<Uuid>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            event_type,
            user_id,
            resource_id: Some(resource_id),
            resource_type,
            action,
            result: AuditResult::Success,
            details: serde_json::json!({}),
            timestamp: Utc::now(),
            ip_address: None,
        }
    }

    /// Mark as failed with reason
    pub fn with_failure(mut self, reason: String) -> Self {
        self.result = AuditResult::Failure(reason);
        self
    }

    /// Mark as denied (permission denied)
    pub fn with_denied(mut self) -> Self {
        self.result = AuditResult::Denied;
        self
    }

    /// Add IP address to log
    pub fn with_ip(mut self, ip: String) -> Self {
        self.ip_address = Some(ip);
        self
    }

    /// Add detail key-value pair
    pub fn with_detail(mut self, key: String, value: serde_json::Value) -> Self {
        let mut details = self.details.as_object_mut()
            .cloned()
            .unwrap_or_else(|| serde_json::Map::new());
        details.insert(key, value);
        self.details = serde_json::Value::Object(details);
        self
    }

    /// Get formatted log message
    pub fn format_message(&self) -> String {
        format!(
            "[{}] {} {}: {} for {} ({})",
            self.timestamp.format("%Y-%m-%d %H:%M:%S"),
            self.event_type,
            self.result,
            self.action,
            self.resource_type,
            self.resource_id.unwrap_or(Uuid::nil())
        )
    }
}

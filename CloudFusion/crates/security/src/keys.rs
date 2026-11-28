//! Key management and storage.

use chrono::{DateTime, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Encryption key with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionKey {
    pub id: String,          // UUID string
    pub version: u32,        // Key version for rotation
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub algorithm: String,
    pub key_data: Vec<u8>,   // Raw key bytes (should be secured in production)
}

impl EncryptionKey {
    /// Create new encryption key
    pub fn new(id: Uuid, key_data: Vec<u8>) -> Self {
        Self {
            id: id.to_string(),
            version: 1,
            created_at: Utc::now(),
            last_used_at: None,
            expires_at: None,
            algorithm: "aes-256-gcm".to_string(),
            key_data,
        }
    }

    /// Check if key is expired
    pub fn is_expired(&self) -> bool {
        self.expires_at
            .map(|exp| Utc::now() >= exp)
            .unwrap_or(false)
    }

    /// Check if key needs rotation based on age
    pub fn needs_rotation(
        &self,
        max_age_days: i32,
    ) -> bool {
        self.since_creation() > max_age_days as i64
    }

    /// Days elapsed since key creation
    pub fn since_creation(&self) -> i64 {
        Utc::now()
            .signed_duration_since(self.created_at)
            .num_days()
    }

    /// Mark key as recently used
    pub fn mark_used(&mut self) {
        self.last_used_at = Some(Utc::now());
    }

    /// Get key bytes (reference only - never clone this!)
    pub fn key_bytes(&self) -> &[u8] {
        &self.key_data
    }

    /// Increment version number
    pub fn increment_version(&mut self) {
        self.version += 1;
    }
}

/// Key manager for handling encryption keys
pub struct KeyManager {
    keys: std::sync::Mutex<
        std::collections::HashMap<String, EncryptionKey>
    >,
    active_key_id: std::sync::Mutex<Option<String>>,
    rotation_policy: RotationPolicy,
}

impl KeyManager {
    /// Create new key manager with default policy
    pub fn new() -> Self {
        Self {
            keys: std::sync::Mutex::new(std::collections::HashMap::new()),
            active_key_id: std::sync::Mutex::new(None),
            rotation_policy: RotationPolicy::default(),
        }
    }

    /// Set rotation policy
    pub fn set_rotation_policy(&mut self, policy: RotationPolicy) {
        self.rotation_policy = policy;
    }

    /// Get rotation policy
    pub fn rotation_policy(&self) -> &RotationPolicy {
        &self.rotation_policy
    }

    /// Add a new encryption key
    pub fn add_key(&self, key: EncryptionKey) -> Result<(), String> {
        let mut keys = self.keys.lock().unwrap();
        if keys.contains_key(&key.id) {
            return Err(format!("Key {} already exists", key.id));
        }
        let key_id = key.id.clone();
        keys.insert(key_id.clone(), key);

        // If no active key, set this one as active
        let mut active = self.active_key_id.lock().unwrap();
        if active.is_none() {
            *active = Some(key_id);
        }

        Ok(())
    }

    /// Generate a new encryption key
    pub fn generate_key(&self) -> Result<EncryptionKey, String> {
        let id = Uuid::new_v4();
        let mut key_data = vec![0u8; 32]; // 256-bit key
        rand::thread_rng().fill_bytes(&mut key_data);

        let key = EncryptionKey::new(id, key_data);
        self.add_key(key.clone())?;
        Ok(key)
    }

    /// Get the active encryption key
    pub fn get_active_key(&self) -> Result<Option<EncryptionKey>, String> {
        let active_id = self.active_key_id.lock().unwrap().clone();

        match active_id {
            Some(id) => {
                let keys = self.keys.lock().unwrap();
                if let Some(key) = keys.get(&id) {
                    if key.is_expired() {
                        return Err(format!("Active key {} is expired", id));
                    }
                    Ok(Some(key.clone()))
                } else {
                    Ok(None)
                }
            }
            None => Ok(None),
        }
    }

    /// Get an encryption key by ID
    pub fn get_key(&self, id: &str) -> Result<Option<EncryptionKey>, String> {
        let keys = self.keys.lock().unwrap();
        Ok(keys.get(id).cloned())
    }

    /// Set the active key (must exist first)
    pub fn set_active_key(&self, id: &str) -> Result<(), String> {
        // Verify key exists and is not expired
        let key = self.get_key(id)?
            .ok_or_else(|| format!("Key {} not found", id))?;

        if key.is_expired() {
            return Err(format!("Cannot set expired key {} as active", id));
        }

        *self.active_key_id.lock().unwrap() = Some(id.to_string());
        Ok(())
    }

    /// Rotate the active key (generate new, keep old for decryption)
    pub fn rotate_active_key(&self) -> Result<EncryptionKey, String> {
        // Generate new key first
        let new_key = self.generate_key()?;

        // Set as active
        self.set_active_key(&new_key.id)?;

        Ok(new_key)
    }

    /// Get all keys (excluding sensitive data)
    pub fn list_keys_summary(&self) -> Vec<KeySummary> {
        let keys = self.keys.lock().unwrap();
        let active_id = self.active_key_id.lock().unwrap().clone();

        keys.values()
            .map(|key| KeySummary {
                id: key.id.clone(),
                version: key.version,
                created_at: key.created_at,
                last_used_at: key.last_used_at,
                is_active: active_id.as_ref() == Some(&key.id),
                is_expired: key.is_expired(),
            })
            .collect()
    }

    /// Clean up expired keys (return count removed)
    pub fn cleanup_expired_keys(&self) -> Result<u32, String> {
        let mut keys = self.keys.lock().unwrap();
        let active_id = self.active_key_id.lock().unwrap().clone();

        let expired_ids: Vec<String> = keys
            .iter()
            .filter(|(_, key)| key.is_expired())
            .map(|(id, _)| id.clone())
            .collect();

        for id in &expired_ids {
            if Some(id) != active_id.as_ref() {
                keys.remove(id);
            }
        }

        Ok(expired_ids.len() as u32)
    }

    /// Check rotation status and recommend action
    pub fn check_rotation_status(&self) -> RotationStatus {
        match self.get_active_key().ok().flatten() {
            Some(active) => {
                let max_age = self.rotation_policy.max_age_days;
                if active.needs_rotation(max_age) {
                    RotationStatus::NeedsRotation {
                        days_overdue: active.since_creation() as i32 - max_age,
                    }
                } else {
                    RotationStatus::Ok {
                        days_until_due: (max_age as i64 - active.since_creation()) as u32,
                    }
                }
            }
            None => RotationStatus::NoActiveKey,
        }
    }

    /// Encrypt data with the active key
    pub fn encrypt_with_active(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        self.get_active_key()?
            .ok_or_else(|| "No active encryption key".to_string())
            .and_then(|key| {
                crate::encryption::encrypt_data(key.key_bytes(), data)
                    .map_err(|e| e.to_string())
            })
    }

    /// Decrypt data with any available key (tries all keys)
    pub fn decrypt_any(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        let keys = self.keys.lock().unwrap();

        for key in keys.values() {
            match crate::encryption::decrypt_data(key.key_bytes(), data) {
                Ok(plaintext) => return Ok(plaintext),
                Err(_) => continue, // Try next key
            }
        }

        Err("Failed to decrypt with any known key".to_string())
    }
}

impl Default for KeyManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary information about a key (without sensitive data)
#[derive(Debug, Clone)]
pub struct KeySummary {
    pub id: String,
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub is_active: bool,
    pub is_expired: bool,
}

impl std::fmt::Display for KeySummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Key {} (v{}, active={}, expired={})",
            self.id,
            self.version,
            if self.is_active { "yes" } else { "no" },
            if self.is_expired { "yes" } else { "no" }
        )
    }
}

/// Rotation policy configuration
#[derive(Debug, Clone)]
pub struct RotationPolicy {
    /// Maximum age for keys before rotation required (days)
    pub max_age_days: i32,
    /// Grace period after expiry (days)
    pub grace_period_days: i32,
}

impl Default for RotationPolicy {
    fn default() -> Self {
        Self {
            max_age_days: 90,   // Rotate every 90 days
            grace_period_days: 7,
        }
    }
}

impl RotationPolicy {
    /// Create new rotation policy with custom settings
    pub fn new(max_age_days: i32, grace_period_days: i32) -> Self {
        Self {
            max_age_days,
            grace_period_days,
        }
    }

    /// Short-term policy for development (rotate monthly)
    pub fn development() -> Self {
        Self::new(30, 7)
    }

    /// Strict policy for compliance (rotate quarterly)
    pub fn strict() -> Self {
        Self::new(90, 14)
    }

    /// Very long rotation for stable environments
    pub fn stable() -> Self {
        Self::new(365, 30)
    }
}

/// Status of key rotation check
#[derive(Debug)]
pub enum RotationStatus {
    Ok { days_until_due: u32 },
    NeedsRotation { days_overdue: i32 },
    NoActiveKey,
}

impl std::fmt::Display for RotationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RotationStatus::Ok { days_until_due } => {
                write!(f, "Key rotation OK, due in {} days", days_until_due)
            }
            RotationStatus::NeedsRotation { days_overdue } => {
                write!(
                    f,
                    "Key rotation required: {} days overdue",
                    days_overdue.abs()
                )
            }
            RotationStatus::NoActiveKey => {
                write!(f, "No active encryption key configured")
            }
        }
    }
}

/// Key store for persistence layer
pub struct KeyStore {
    /// In-memory storage (in production: secure vault like HashiCorp Vault)
    #[allow(dead_code)]
    keys: std::sync::Mutex<
        std::collections::HashMap<String, EncryptionKey>
    >,
    active_id: std::sync::Mutex<Option<String>>,
}

impl KeyStore {
    /// Create new empty key store
    pub fn new() -> Self {
        Self {
            keys: std::sync::Mutex::new(std::collections::HashMap::new()),
            active_id: std::sync::Mutex::new(None),
        }
    }

    /// Load keys from secure storage (placeholder for actual implementation)
    pub fn load_from_storage(&self) -> Result<(), String> {
        // In production, this would load from encrypted storage or secure vault
        Ok(())
    }

    /// Save current state to secure storage
    pub fn save_to_storage(&self) -> Result<(), String> {
        // In production, this would persist to encrypted storage
        Ok(())
    }

    /// Get active key ID
    pub fn get_active_id(&self) -> Option<String> {
        self.active_id.lock().unwrap().clone()
    }
}

impl Default for KeyStore {
    fn default() -> Self {
        Self::new()
    }
}

//! Credential vault for storing sensitive data.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::SecurityError;

/// Type of credential being stored
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CredentialType {
    /// Cloud provider API credentials (Google Drive, OneDrive, etc.)
    CloudProvider,
    /// Database connection credentials
    Database,
    /// Third-party service credentials (Slack, email services, etc.)
    Service,
    /// Custom application credentials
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

/// Entry in the credential vault
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialEntry {
    /// Unique identifier for this credential
    pub id: Uuid,
    /// Human-readable name
    pub name: String,
    /// Type of credential
    pub credential_type: CredentialType,
    /// Labels/tags for categorization
    pub labels: Vec<String>,
    /// Encrypted secret value
    pub encrypted_secret: String,
    /// Nonce for this encryption (first 12 bytes)
    pub nonce: String,
    /// Salt for password derivation (if used)
    pub salt: Option<String>,
    /// Secret metadata (key-value pairs)
    pub metadata: HashMap<String, serde_json::Value>,
    /// Created timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Last updated timestamp
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl CredentialEntry {
    /// Create new credential entry
    pub fn new(
        id: Uuid,
        name: String,
        credential_type: CredentialType,
    ) -> Self {
        Self {
            id,
            name,
            credential_type,
            labels: vec![],
            encrypted_secret: String::new(),
            nonce: String::new(),
            salt: None,
            metadata: HashMap::new(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    /// Add a label/tag to this credential
    pub fn with_label(mut self, label: String) -> Self {
        self.labels.push(label);
        self
    }

    /// Add metadata key-value pair
    pub fn with_metadata(
        mut self,
        key: String,
        value: serde_json::Value,
    ) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Encrypt and set the secret using master key
    pub fn encrypt_with_key(
        &mut self,
        secret: &str,
        key: &[u8],
    ) -> Result<(), SecurityError> {
        let payload = crate::encryption::EncryptedPayload::from_key(key, secret)?;

        self.encrypted_secret = payload.ciphertext;
        self.nonce = payload.nonce;
        self.updated_at = chrono::Utc::now();

        Ok(())
    }

    /// Encrypt and set the secret using password (with salt)
    pub fn encrypt_with_password(
        &mut self,
        secret: &str,
        master_password: &str,
    ) -> Result<(), SecurityError> {
        let payload = crate::encryption::EncryptedPayload::from_password(
            master_password,
            secret,
        )?;

        self.encrypted_secret = payload.ciphertext;
        self.nonce = payload.nonce;
        self.salt = payload.salt;
        self.updated_at = chrono::Utc::now();

        Ok(())
    }

    /// Decrypt the secret using master key
    pub fn decrypt_with_key(&self, key: &[u8]) -> Result<String, SecurityError> {
        crate::encryption::EncryptedPayload::from_key(key, self.name.as_str())?; // validation
        let payload = crate::encryption::EncryptedPayload {
            algorithm: "aes-256-gcm".to_string(),
            version: 1,
            ciphertext: self.encrypted_secret.clone(),
            nonce: self.nonce.clone(),
            salt: None,
        };

        payload.decrypt_with_key(key)
    }

    /// Decrypt the secret using password
    pub fn decrypt_with_password(&self, password: &str) -> Result<String, SecurityError> {
        if let Some(salt_str) = &self.salt {
            let payload = crate::encryption::EncryptedPayload {
                algorithm: "aes-256-gcm".to_string(),
                version: 1,
                ciphertext: self.encrypted_secret.clone(),
                nonce: self.nonce.clone(),
                salt: Some(salt_str.clone()),
            };

            payload.decrypt_with_password(password)
        } else {
            Err(SecurityError::DecryptionFailed)
        }
    }

    /// Search credentials by label
    pub fn has_label(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l == label)
    }

    /// Get metadata value if present
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }
}

/// Credential vault for secure storage and management
pub struct CredentialVault {
    entries: std::sync::Mutex<HashMap<Uuid, CredentialEntry>>,
    master_key: std::sync::Mutex<Option<[u8; 32]>>,
    locked: std::sync::Mutex<bool>,
}

impl CredentialVault {
    /// Create new unencrypted vault
    pub fn new() -> Self {
        Self {
            entries: std::sync::Mutex::new(HashMap::new()),
            master_key: std::sync::Mutex::new(None),
            locked: std::sync::Mutex::new(false),
        }
    }

    /// Lock the vault (require re-authentication)
    pub fn lock(&self) -> Result<(), SecurityError> {
        let mut is_locked = self.locked.lock().unwrap();
        if *is_locked {
            return Err(SecurityError::VaultLocked);
        }
        *is_locked = true;
        *self.master_key.lock().unwrap() = None;
        Ok(())
    }

    /// Unlock the vault with master key
    pub fn unlock_with_key(&self, key: [u8; 32]) -> Result<(), SecurityError> {
        let mut is_locked = self.locked.lock().unwrap();
        if !*is_locked {
            return Err(SecurityError::AlreadyUnlocked);
        }

        *is_locked = false;
        *self.master_key.lock().unwrap() = Some(key);
        Ok(())
    }

    /// Unlock the vault with password
    pub fn unlock_with_password(&self, password: &str) -> Result<(), SecurityError> {
        use crate::encryption::{generate_salt, derive_key_from_password};

        let salt = generate_salt()?;
        let key = derive_key_from_password(password, &salt)?;

        self.unlock_with_key(key.try_into()
            .map_err(|_| SecurityError::KeyDerivationFailed("key length mismatch".to_string()))?)
    }

    /// Check if vault is locked
    pub fn is_locked(&self) -> bool {
        *self.locked.lock().unwrap()
    }

    /// Get master key if available
    pub fn get_master_key(&self) -> Option<[u8; 32]> {
        self.master_key.lock().unwrap().clone()
    }

    /// Store a new credential (must be unlocked or using in-memory key)
    pub fn store(
        &self,
        mut entry: CredentialEntry,
        use_password_encryption: bool,
    ) -> Result<(), SecurityError> {
        if self.master_key.lock().unwrap().is_none() && !use_password_encryption {
            return Err(SecurityError::MasterKeyRequired);
        }

        let mut entries = self.entries.lock().unwrap();

        // Check for duplicate name within type
        if entries.values().any(|e| e.name == entry.name) {
            return Err(SecurityError::PermissionDenied(format!(
                "Credential '{}' already exists",
                entry.name
            )));
        }

        let master_key = self.master_key.lock().unwrap();
        if let Some(key) = master_key.as_ref() {
            let secret = entry
                .metadata
                .get("secret")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            entry.encrypt_with_key(&secret, key)?;
        }

        entries.insert(entry.id, entry);
        Ok(())
    }

    /// Retrieve a credential by ID
    pub fn get(&self, id: Uuid) -> Result<Option<CredentialEntry>, SecurityError> {
        let entries = self.entries.lock().unwrap();
        Ok(entries.get(&id).cloned())
    }

    /// Delete a credential
    pub fn delete(&self, id: Uuid) -> Result<bool, SecurityError> {
        let mut entries = self.entries.lock().unwrap();
        Ok(entries.remove(&id).is_some())
    }

    /// List all credentials with metadata (not secrets)
    pub fn list(&self) -> Vec<CredentialSummary> {
        let entries = self.entries.lock().unwrap();

        entries.values()
            .map(|entry| CredentialSummary {
                id: entry.id,
                name: entry.name.clone(),
                credential_type: entry.credential_type.clone(),
                labels: entry.labels.clone(),
                created_at: entry.created_at,
                updated_at: entry.updated_at,
            })
            .collect()
    }

    /// Search credentials by label
    pub fn search_by_label(&self, label: &str) -> Vec<CredentialEntry> {
        let entries = self.entries.lock().unwrap();

        entries.values()
            .filter(|entry| entry.has_label(label))
            .cloned()
            .collect()
    }

    /// Search credentials by type
    pub fn search_by_type(&self, credential_type: CredentialType) -> Vec<CredentialEntry> {
        let entries = self.entries.lock().unwrap();

        entries.values()
            .filter(|entry| entry.credential_type == credential_type)
            .cloned()
            .collect()
    }

    /// Get count of stored credentials
    pub fn count(&self) -> usize {
        self.entries.lock().unwrap().len()
    }

    /// Update an existing credential's name/labels (not secret without re-encryption)
    pub fn update_metadata(
        &self,
        id: Uuid,
        new_name: Option<String>,
        new_labels: Option<Vec<String>>,
        metadata_update: HashMap<String, serde_json::Value>,
    ) -> Result<bool, SecurityError> {
        let mut entries = self.entries.lock().unwrap();

        if let Some(entry) = entries.get_mut(&id) {
            if let Some(name) = new_name {
                entry.name = name;
            }
            if let Some(labels) = new_labels {
                entry.labels = labels;
            }
            for (key, value) in metadata_update {
                entry.metadata.insert(key, value);
            }
            entry.updated_at = chrono::Utc::now();
            Ok(true)
        } else {
            Err(SecurityError::KeyNotFound(id.to_string()))
        }
    }

    /// Backup all credentials (encrypted)
    pub fn backup(&self) -> Result<String, SecurityError> {
        let entries = self.entries.lock().unwrap();

        let mut map = std::collections::HashMap::new();
        for entry in entries.values() {
            // For backup, we serialize the encrypted form
            let serialized = serde_json::to_string(entry)
                .map_err(|e| SecurityError::Internal(e.to_string()))?;
            map.insert(entry.id.to_string(), serialized);
        }

        let backup_data = serde_json::to_string_pretty(&map)
            .map_err(|e| SecurityError::Internal(e.to_string()))?;

        Ok(backup_data)
    }
}

impl Default for CredentialVault {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary of credential without sensitive data
#[derive(Debug, Clone)]
pub struct CredentialSummary {
    pub id: Uuid,
    pub name: String,
    pub credential_type: CredentialType,
    pub labels: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl std::fmt::Display for CredentialSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} ({}) - Created: {}, Labels: {}",
            self.name,
            self.credential_type,
            self.created_at.format("%Y-%m-%d %H:%M"),
            self.labels.join(", ")
        )
    }
}

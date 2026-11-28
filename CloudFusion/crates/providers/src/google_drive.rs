//! Google Drive provider adapter implementation.
//! 
//! This adapter uses Rclone as the execution engine for all Google Drive operations.
//! Rclone handles OAuth2 token management, API rate limits, and protocol specifics.

use crate::{ProviderAdapter, FileEntry, ProviderCapabilities};
use cf_core::CloudFusionError;
use crate::capabilities::GOOGLE_DRIVE_CAPS;
use serde::{Deserialize, Serialize};

/// Configuration for a Google Drive connection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleDriveConfig {
    /// Remote name configured in Rclone (e.g., "cloudfusion-gdrive")
    pub remote: String,
    /// Base path within Google Drive to use as root
    pub root_path: Option<String>,
}

impl Default for GoogleDriveConfig {
    fn default() -> Self {
        Self {
            remote: "cloudfusion-gdrive".to_string(),
            root_path: None,
        }
    }
}

/// Google Drive provider adapter using Rclone backend.
pub struct GoogleDriveAdapter {
    config: GoogleDriveConfig,
}

impl GoogleDriveAdapter {
    pub fn new(config: GoogleDriveConfig) -> Self {
        Self { config }
    }

    /// Build the full remote path with optional root prefix.
    fn full_path(&self, path: &str) -> String {
        match &self.config.root_path {
            Some(root) if !root.is_empty() && path != "/" => {
                format!("{}:{}{}", self.config.remote, root, path)
            }
            _ => format!("{}:{}", self.config.remote, path),
        }
    }
}

impl ProviderAdapter for GoogleDriveAdapter {
    fn provider_name(&self) -> &str {
        "google_drive"
    }

    async fn list_files(&self, path: &str) -> Result<Vec<FileEntry>, CloudFusionError> {
        let remote_path = self.full_path(path);
        
        // Use rclone ljson for JSON output listing
        let json_str = tokio::process::Command::new("rclone")
            .args(["ljson", &remote_path])
            .output()
            .await
            .map_err(|e| CloudFusionError::Provider(format!("rclone exec failed: {}", e)))?;

        if !json_str.status.success() {
            let stderr = String::from_utf8_lossy(&json_str.stderr).to_string();
            return Err(CloudFusionError::Provider(stderr));
        }

        let output = String::from_utf8_lossy(&json_str.stdout);
        
        if output.is_empty() {
            return Ok(vec![]);
        }

        // Handle both array and newline-delimited JSON
        let entries: Vec<Entry> = match serde_json::from_str(output.as_ref()) {
            Ok(entries) => entries,
            Err(_) => {
                // Try parsing line-delimited JSON
                let mut entries = Vec::new();
                for line in output.lines() {
                    if let Ok(entry) = serde_json::from_str::<Entry>(line) {
                        entries.push(entry);
                    }
                }
                entries
            }
        };

        Ok(entries.into_iter().map(|e| e.into()).collect())
    }

    async fn get_file(&self, path: &str) -> Result<Option<FileEntry>, CloudFusionError> {
        let _remote_path = self.full_path(path);
        
        // Use rclone ljson with filter to get single item
        let json_str = tokio::process::Command::new("rclone")
            .args(["ljson", &format!("{}:", self.config.remote)])
            .env("RCLONE_CONFIG_{}_REMOTE_ROOT", path)
            .output()
            .await
            .map_err(|e| CloudFusionError::Provider(format!("rclone exec failed: {}", e)))?;

        if !json_str.status.success() {
            return Err(CloudFusionError::Provider("file not found".into()));
        }

        let output = String::from_utf8_lossy(&json_str.stdout);
        
        if output.is_empty() {
            return Ok(None);
        }

        match serde_json::from_str::<Vec<Entry>>(&output) {
            Ok(mut entries) => match entries.pop() {
                Some(entry) => Ok(Some(entry.into())),
                None => Ok(None),
            },
            Err(_) => Ok(None),
        }
    }

    async fn download(&self, path: &str) -> Result<Vec<u8>, CloudFusionError> {
        let remote_path = self.full_path(path);
        let temp_file = tempfile::NamedTempFile::new()
            .map_err(|e| CloudFusionError::Provider(format!("temp file error: {}", e)))?;

        tokio::process::Command::new("rclone")
            .args(["copy", &remote_path, temp_file.path().to_str().unwrap()])
            .output()
            .await
            .map_err(|e| CloudFusionError::Provider(format!("rclone exec failed: {}", e)))?;

        std::fs::read(temp_file.path())
            .map_err(|e| CloudFusionError::Provider(format!("read error: {}", e)))
    }

    async fn upload(&self, path: &str, data: Vec<u8>) -> Result<(), CloudFusionError> {
        let remote_path = self.full_path(path);
        
        // Write to temp file first
        let mut temp_file = tempfile::NamedTempFile::new()
            .map_err(|e| CloudFusionError::Provider(format!("temp file error: {}", e)))?;
        
        std::fs::write(&mut temp_file, &data)
            .map_err(|e| CloudFusionError::Provider(format!("write error: {}", e)))?;

        tokio::process::Command::new("rclone")
            .args(["copy", temp_file.path().to_str().unwrap(), &remote_path])
            .output()
            .await
            .map_err(|e| CloudFusionError::Provider(format!("rclone exec failed: {}", e)))?;

        Ok(())
    }

    async fn delete(&self, path: &str) -> Result<(), CloudFusionError> {
        let remote_path = self.full_path(path);
        
        tokio::process::Command::new("rclone")
            .args(["delete", &remote_path])
            .output()
            .await
            .map_err(|e| CloudFusionError::Provider(format!("rclone exec failed: {}", e)))?;

        Ok(())
    }

    async fn rename(&self, from: &str, to: &str) -> Result<(), CloudFusionError> {
        let from_path = self.full_path(from);
        let to_path = self.full_path(to);
        
        tokio::process::Command::new("rclone")
            .args(["move", &from_path, &to_path])
            .output()
            .await
            .map_err(|e| CloudFusionError::Provider(format!("rclone exec failed: {}", e)))?;

        Ok(())
    }

    async fn copy(&self, from: &str, to: &str) -> Result<(), CloudFusionError> {
        let from_path = self.full_path(from);
        let to_path = self.full_path(to);
        
        tokio::process::Command::new("rclone")
            .args(["copy", &from_path, &to_path])
            .output()
            .await
            .map_err(|e| CloudFusionError::Provider(format!("rclone exec failed: {}", e)))?;

        Ok(())
    }

    async fn capabilities(&self) -> ProviderCapabilities {
        GOOGLE_DRIVE_CAPS
    }
}

/// Internal structure for rclone listjson output.
#[allow(non_snake_case)]
#[derive(Debug, Clone, Deserialize)]
struct Entry {
    Name: String,
    Size: u64,
    ModTime: String,
    IsDir: bool,
    MimeType: Option<String>,
    Path: Option<String>,
}

impl From<Entry> for FileEntry {
    fn from(entry: Entry) -> Self {
        Self {
            path: entry.Path.unwrap_or_default(),
            name: entry.Name,
            size: entry.Size,
            is_dir: entry.IsDir,
            modified: if entry.ModTime.is_empty() { None } else { Some(entry.ModTime) },
            mime_type: entry.MimeType,
            checksum: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_name_is_google_drive() {
        let adapter = GoogleDriveAdapter::new(GoogleDriveConfig::default());
        assert_eq!(adapter.provider_name(), "google_drive");
    }

    #[test]
    fn full_path_with_root() {
        let config = GoogleDriveConfig {
            remote: "gdrive".to_string(),
            root_path: Some("/backup".to_string()),
        };
        let adapter = GoogleDriveAdapter::new(config);
        assert_eq!(adapter.full_path("/folder"), "gdrive:/backup/folder");
    }

    #[test]
    fn full_path_without_root() {
        let config = GoogleDriveConfig::default();
        let adapter = GoogleDriveAdapter::new(config);
        assert_eq!(adapter.full_path("/folder"), "cloudfusion-gdrive:/folder");
    }
}

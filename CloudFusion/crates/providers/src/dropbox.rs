//! Dropbox provider adapter implementation.
//! 
//! This adapter uses Rclone as the execution engine for all Dropbox operations.

use crate::{ProviderAdapter, FileEntry, ProviderCapabilities};
use cf_core::CloudFusionError;
use crate::capabilities::DROPBOX_CAPS;
use serde::{Deserialize, Serialize};

/// Configuration for a Dropbox connection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropboxConfig {
    /// Remote name configured in Rclone (e.g., "cloudfusion-dropbox")
    pub remote: String,
    /// Base path within Dropbox to use as root
    pub root_path: Option<String>,
}

impl Default for DropboxConfig {
    fn default() -> Self {
        Self {
            remote: "cloudfusion-dropbox".to_string(),
            root_path: None,
        }
    }
}

/// Dropbox provider adapter using Rclone backend.
pub struct DropboxAdapter {
    config: DropboxConfig,
}

impl DropboxAdapter {
    pub fn new(config: DropboxConfig) -> Self {
        Self { config }
    }

    fn full_path(&self, path: &str) -> String {
        match &self.config.root_path {
            Some(root) if !root.is_empty() && path != "/" => {
                format!("{}:{}{}", self.config.remote, root, path)
            }
            _ => format!("{}:{}", self.config.remote, path),
        }
    }
}

impl ProviderAdapter for DropboxAdapter {
    fn provider_name(&self) -> &str {
        "dropbox"
    }

    async fn list_files(&self, path: &str) -> Result<Vec<FileEntry>, CloudFusionError> {
        let remote_path = self.full_path(path);
        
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

        let entries: Vec<Entry> = match serde_json::from_str(output.as_ref()) {
            Ok(entries) => entries,
            Err(_) => {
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
        
        let json_str = tokio::process::Command::new("rclone")
            .args(["ljson", &format!("{}:", self.config.remote)])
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
        DROPBOX_CAPS
    }
}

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
    fn provider_name_is_dropbox() {
        let adapter = DropboxAdapter::new(DropboxConfig::default());
        assert_eq!(adapter.provider_name(), "dropbox");
    }

    #[test]
    fn full_path_with_root() {
        let config = DropboxConfig {
            remote: "dropbox".to_string(),
            root_path: Some("/backup".to_string()),
        };
        let adapter = DropboxAdapter::new(config);
        assert_eq!(adapter.full_path("/folder"), "dropbox:/backup/folder");
    }
}

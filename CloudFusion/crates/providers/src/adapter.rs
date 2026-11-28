//! Common provider adapter interface.

use serde::{Deserialize, Serialize};
use cf_core::CloudFusionError;

/// Capabilities advertised by a provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub supports_copy: bool,
    pub supports_move: bool,
    pub supports_checksum: bool,
    pub supports_resume: bool,
    pub supports_chunked_upload: bool,
}

/// A file entry from a provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    pub modified: Option<String>,
    pub mime_type: Option<String>,
    pub checksum: Option<String>,
}

/// Common adapter trait all providers implement.
#[allow(async_fn_in_trait)]
pub trait ProviderAdapter: Send + Sync {
    fn provider_name(&self) -> &str;

    async fn list_files(&self, path: &str) -> Result<Vec<FileEntry>, CloudFusionError>;
    async fn get_file(&self, path: &str) -> Result<Option<FileEntry>, CloudFusionError>;
    async fn download(&self, path: &str) -> Result<Vec<u8>, CloudFusionError>;
    async fn upload(&self, path: &str, data: Vec<u8>) -> Result<(), CloudFusionError>;
    async fn delete(&self, path: &str) -> Result<(), CloudFusionError>;
    async fn rename(&self, from: &str, to: &str) -> Result<(), CloudFusionError>;
    async fn copy(&self, from: &str, to: &str) -> Result<(), CloudFusionError>;
    async fn capabilities(&self) -> ProviderCapabilities;
}

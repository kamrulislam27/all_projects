//! Core transfer operations abstraction.

use std::sync::Arc;
use tokio::fs;
use tokio::io::AsyncReadExt;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::error::TransferError;
use crate::types::{FileItem, ProviderType, TransferLocation, TransferOptions, TransferResult};

/// Operations trait for different storage providers
#[async_trait::async_trait]
pub trait StorageProvider: Send + Sync {
    /// List files in a directory
    async fn list_files(&self, location: &TransferLocation) -> Result<Vec<FileItem>, TransferError>;

    /// Get file metadata
    async fn get_metadata(&self, location: &TransferLocation) -> Result<FileItem, TransferError>;

    /// Check if path exists
    async fn exists(&self, location: &TransferLocation) -> Result<bool, TransferError>;

    /// Create directory
    async fn create_directory(&self, location: &TransferLocation) -> Result<(), TransferError>;

    /// Upload a file
    async fn upload_file(
        &self,
        source_path: &str,
        location: &TransferLocation,
        options: &TransferOptions,
    ) -> Result<TransferResult, TransferError>;

    /// Download a file
    async fn download_file(
        &self,
        location: &TransferLocation,
        dest_path: &str,
        options: &TransferOptions,
    ) -> Result<TransferResult, TransferError>;

    /// Delete a file or directory
    async fn delete(&self, location: &TransferLocation) -> Result<(), TransferError>;

    /// Get free space available (for local provider)
    async fn get_free_space(&self) -> Result<u64, TransferError> {
        Err(TransferError::Internal("Free space not supported for this provider".to_string()))
    }

    /// Copy within same provider
    async fn copy(
        &self,
        source: &TransferLocation,
        dest: &TransferLocation,
        options: &TransferOptions,
    ) -> Result<TransferResult, TransferError> {
        // Default implementation: download then upload
        let metadata = self.get_metadata(source).await?;

        if metadata.is_directory {
            return Err(TransferError::Internal("Directory copy not supported".to_string()));
        }

        let _result = self.download_file(source, "/tmp/copy_temp", options).await?;
        let upload_result = self.upload_file("/tmp/copy_temp", dest, options).await?;

        // Cleanup temp file
        let _ = fs::remove_file("/tmp/copy_temp").await;

        Ok(upload_result)
    }
}

/// Transfer operations coordinator
pub struct TransferOperations {
    providers: std::sync::Mutex<
        std::collections::HashMap<ProviderType, Arc<dyn StorageProvider>>
    >,
}

impl TransferOperations {
    pub fn new() -> Self {
        Self {
            providers: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Register a storage provider
    pub fn register_provider<P: StorageProvider + 'static>(
        &self,
        provider_type: ProviderType,
        provider: P,
    ) {
        let mut providers = self.providers.lock().unwrap();
        providers.insert(provider_type, Arc::new(provider));
    }

    /// Get a storage provider by type
    pub fn get_provider(
        &self,
        provider_type: &ProviderType,
    ) -> Option<Arc<dyn StorageProvider>> {
        self.providers.lock().unwrap().get(provider_type).cloned()
    }

    /// Validate paths for transfer
    pub async fn validate_paths(
        &self,
        source: &TransferLocation,
        dest: &TransferLocation,
    ) -> Result<(bool, bool), TransferError> {
        let source_provider = self.get_provider(&source.provider)
            .ok_or_else(|| TransferError::ProviderError {
                provider: source.provider.to_string(),
                error: "Provider not registered".to_string(),
            })?;

        let dest_provider = self.get_provider(&dest.provider)
            .ok_or_else(|| TransferError::ProviderError {
                provider: dest.provider.to_string(),
                error: "Provider not registered".to_string(),
            })?;

        let source_exists = source_provider.exists(source).await?;
        let dest_exists = dest_provider.exists(dest).await?;

        Ok((source_exists, dest_exists))
    }

    /// Execute a cross-provider transfer
    pub async fn execute_transfer(
        &self,
        source: &TransferLocation,
        dest: &TransferLocation,
        options: &TransferOptions,
        progress_callback: Option<Box<dyn Fn(i32) + Send + Sync>>,
    ) -> Result<TransferResult, TransferError> {
        let _ = progress_callback;
        info!(
            "Starting transfer: {} -> {}",
            source.provider, dest.provider
        );

        let start_time = std::time::Instant::now();

        // Validate paths exist
        let (source_exists, _dest_exists) = self.validate_paths(source, dest).await?;

        if !source_exists {
            return Err(TransferError::SourceNotFound(format!(
                "Source not found: {:?}", source.path
            )));
        }

        // If destination is on a different provider, use copy via temp storage
        if source.provider != dest.provider {
            return self.execute_cross_provider_transfer(source, dest, options).await;
        }

        // Same provider - direct copy
        let provider = self.get_provider(&source.provider)
            .ok_or_else(|| TransferError::ProviderError {
                provider: source.provider.to_string(),
                error: "Provider not registered".to_string(),
            })?;

        let result = provider.copy(source, dest, options).await;

        if let Ok(ref r) = result {
            info!(
                "Transfer completed: {} bytes in {:.2}s",
                r.bytes_transferred,
                start_time.elapsed().as_secs_f64()
            );
        }

        result
    }

    /// Execute a cross-provider transfer (requires temp storage)
    async fn execute_cross_provider_transfer(
        &self,
        source: &TransferLocation,
        dest: &TransferLocation,
        options: &TransferOptions,
    ) -> Result<TransferResult, TransferError> {
        let source_provider = self.get_provider(&source.provider)
            .ok_or_else(|| TransferError::ProviderError {
                provider: source.provider.to_string(),
                error: "Source provider not registered".to_string(),
            })?;

        let dest_provider = self.get_provider(&dest.provider)
            .ok_or_else(|| TransferError::ProviderError {
                provider: dest.provider.to_string(),
                error: "Dest provider not registered".to_string(),
            })?;

        // Get source metadata
        let metadata = source_provider.get_metadata(source).await?;

        if metadata.is_directory {
            return Err(TransferError::Internal(
                "Directory cross-provider transfer not yet supported".to_string()
            ));
        }

        // For now, we'll implement a basic approach: download to temp, upload to dest
        let temp_path = format!("/tmp/transfer_{}.tmp", Uuid::new_v4());

        let _download_result = source_provider
            .download_file(source, &temp_path, options)
            .await?;

        let upload_result = dest_provider
            .upload_file(&temp_path, dest, options)
            .await;

        // Cleanup temp file
        let _ = fs::remove_file(&temp_path).await;

        match upload_result {
            Ok(result) => Ok(result),
            Err(e) => {
                error!("Cross-provider transfer failed: {}", e);
                Err(e)
            }
        }
    }

    /// Check disk space availability
    pub async fn check_space_required(
        &self,
        location: &TransferLocation,
        required_bytes: u64,
    ) -> Result<bool, TransferError> {
        let provider = self.get_provider(&location.provider)
            .ok_or_else(|| TransferError::ProviderError {
                provider: location.provider.to_string(),
                error: "Provider not registered".to_string(),
            })?;

        match provider.get_free_space().await {
            Ok(available) => Ok(available >= required_bytes),
            Err(e) => {
                warn!("Could not check available space: {}", e);
                Ok(true) // Assume sufficient if we can't determine
            }
        }
    }

    /// Calculate checksum of a file
    pub async fn calculate_checksum(
        &self,
        path: &str,
    ) -> Result<String, TransferError> {
        let mut file = match fs::File::open(path).await {
            Ok(f) => f,
            Err(_) => return Err(TransferError::SourceNotFound(path.to_string())),
        };

        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        let mut buffer = [0u8; 8192];

        loop {
            match file.read(&mut buffer).await {
                Ok(0) => break,
                Ok(n) => n.hash(&mut hasher),
                Err(e) => return Err(TransferError::Internal(e.to_string())),
            }
        }

        Ok(format!("{:x}", hasher.finish()))
    }
}

impl Default for TransferOperations {
    fn default() -> Self {
        Self::new()
    }
}

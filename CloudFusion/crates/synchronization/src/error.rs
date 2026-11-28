//! Error types for synchronization operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("Path mismatch: {0}")]
    PathMismatch(String),

    #[error("Sync conflict detected: {0}")]
    Conflict(String),

    #[error("Watch failed: {0}")]
    WatchFailed(String),

    #[error("State corruption: {0}")]
    StateCorruption(String),

    #[error("Sync paused: {0}")]
    Paused(String),

    #[error("Provider error: {0} - {1}")]
    ProviderError(String, String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Disk full at destination: {0}")]
    DiskFull(String),

    #[error("Cycle detected in file tree: {0}")]
    CycleDetected(String),

    #[error("File locked: {0}")]
    FileLocked(String),

    #[error("Invalid checksum: expected={expected}, actual={actual}")]
    InvalidChecksum { expected: String, actual: String },

    #[error("Sync cancelled by user")]
    Cancelled,

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for SyncError {
    fn from(err: sqlx::Error) -> Self {
        SyncError::Internal(err.to_string())
    }
}

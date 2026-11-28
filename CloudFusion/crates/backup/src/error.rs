//! Error types for backup operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum BackupError {
    #[error("Backup already in progress: {0}")]
    AlreadyInProgress(String),

    #[error("Backup not found: {0}")]
    NotFound(String),

    #[error("Insufficient disk space for backup: required={required}, available={available}")]
    InsufficientSpace { required: u64, available: u64 },

    #[error("Source path does not exist: {0}")]
    SourceNotFound(String),

    #[error("Backup destination unreachable: {0}")]
    DestinationUnreachable(String),

    #[error("Restore failed: {0}")]
    RestoreFailed(String),

    #[error("Invalid backup format: {0}")]
    InvalidFormat(String),

    #[error("Verification failed: checksum mismatch for {0}")]
    VerificationFailed(String),

    #[error("Compression failed: {0}")]
    CompressionFailed(String),

    #[error("Upload failed: {0}")]
    UploadFailed(String),

    #[error("Cleanup error: {0}")]
    CleanupError(String),

    #[error("Backup cancelled by user")]
    Cancelled,

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for BackupError {
    fn from(err: sqlx::Error) -> Self {
        BackupError::Internal(err.to_string())
    }
}

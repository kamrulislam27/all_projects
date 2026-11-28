//! Error types for transfer operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransferError {
    #[error("Source not found: {0}")]
    SourceNotFound(String),

    #[error("Destination already exists: {0}")]
    DestinationExists(String),

    #[error("Transfer cancelled: {0}")]
    Cancelled(String),

    #[error("Transfer failed: {0}")]
    Failed(String),

    #[error("Provider error: {provider} - {error}")]
    ProviderError { provider: String, error: String },

    #[error("Path validation error: {0}")]
    PathValidationError(String),

    #[error("Insufficient permissions for: {0}")]
    InsufficientPermissions(String),

    #[error("Disk space insufficient: required={required}, available={available}")]
    InsufficientSpace { required: u64, available: u64 },

    #[error("Transfer paused: {0}")]
    Paused(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for TransferError {
    fn from(err: sqlx::Error) -> Self {
        TransferError::Internal(err.to_string())
    }
}

impl From<job_engine::JobError> for TransferError {
    fn from(err: job_engine::JobError) -> Self {
        TransferError::Internal(err.to_string())
    }
}
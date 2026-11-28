//! CloudFusion error types.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CloudFusionError {
    #[error("not found: {0}")]
    NotFound(String),

    #[error("unauthorized")]
    Unauthorized,

    #[error("forbidden: {0}")]
    Forbidden(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("database error: {0}")]
    Database(String),

    #[error("provider error: {0}")]
    Provider(String),

    #[error("internal error: {0}")]
    Internal(String),

    #[error("conflict: {0}")]
    Conflict(String),
}

impl From<sqlx::Error> for CloudFusionError {
    fn from(err: sqlx::Error) -> Self {
        CloudFusionError::Database(err.to_string())
    }
}

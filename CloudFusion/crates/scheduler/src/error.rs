//! Error types for the scheduler.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SchedulerError {
    #[error("Invalid cron expression: {0}")]
    InvalidCron(String),

    #[error("Schedule not found: {0}")]
    NotFound(String),

    #[error("Duplicate schedule: {0}")]
    Duplicate(String),

    #[error("Scheduler already running")]
    AlreadyRunning,

    #[error("Scheduler not running")]
    NotRunning,

    #[error("Failed to parse time: {0}")]
    ParseTime(String),

    #[error("Job execution failed: {0}")]
    JobExecutionFailed(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<chrono::ParseError> for SchedulerError {
    fn from(err: chrono::ParseError) -> Self {
        SchedulerError::ParseTime(err.to_string())
    }
}

impl From<sqlx::Error> for SchedulerError {
    fn from(err: sqlx::Error) -> Self {
        SchedulerError::Internal(err.to_string())
    }
}

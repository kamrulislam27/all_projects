//! Job status utilities and monitoring.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Extended job information with status tracking
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct JobStatusInfo {
    pub id: uuid::Uuid,
    pub job_type: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub progress_percent: Option<i32>,
    pub error_message: Option<String>,
}

/// Job progress update handler
pub type ProgressHandler = Box<
    dyn Fn(uuid::Uuid, i32, &str) + Send + Sync + 'static,
>;

/// Status monitor for ongoing jobs
pub struct JobMonitor {
    handlers: std::sync::Mutex<Vec<ProgressHandler>>,
}

impl JobMonitor {
    pub fn new() -> Self {
        Self {
            handlers: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// Register a progress update handler
    pub fn register_handler(&self, handler: ProgressHandler) {
        let mut handlers = self.handlers.lock().unwrap();
        handlers.push(handler);
    }

    /// Notify all registered handlers of a progress update
    pub fn notify_progress(&self, job_id: uuid::Uuid, percent: i32, message: &str) {
        let handlers = self.handlers.lock().unwrap();
        for handler in handlers.iter() {
            handler(job_id, percent, message);
        }
    }

    /// Get current status of a job
    pub async fn get_job_status(
        pool: database::DatabasePool,
        job_id: uuid::Uuid,
    ) -> Result<Option<JobStatusInfo>, Box<dyn std::error::Error + Send + Sync>> {
        let row = sqlx::query_as::<_, JobStatusInfo>(
            r#"
            SELECT id, job_type, status, created_at, started_at, completed_at,
                   COALESCE(NULLIF(metadata->>'progress_percent', '')::int, 0) as progress_percent,
                   error_message
            FROM jobs
            WHERE id = $1
            "#,
        )
        .bind(job_id)
        .fetch_optional(pool.pool())
        .await?;

        Ok(row)
    }

    /// Update job progress metadata
    pub async fn update_progress(
        pool: database::DatabasePool,
        job_id: uuid::Uuid,
        percent: i32,
        message: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let percent_str = percent.to_string();
        let msg_val = serde_json::Value::String(message.to_string());
        let percent_val = serde_json::Value::String(percent_str.clone());

        sqlx::query(
            r#"
            UPDATE jobs
            SET metadata = jsonb_set(
                COALESCE(metadata, '{}'::jsonb),
                '{progress_percent}',
                $2::jsonb,
                true
            ),
            metadata = jsonb_set(
                COALESCE(metadata, '{}'::jsonb),
                '{status_message}',
                $3::jsonb,
                true
            )
            WHERE id = $1
            "#,
        )
        .bind(job_id)
        .bind(percent_val)
        .bind(msg_val)
        .execute(pool.pool())
        .await?;

        Ok(())
    }
}

impl Default for JobMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// Status polling utility with exponential backoff
pub struct StatusPoller;

impl StatusPoller {
    /// Poll job status until completion or timeout
    pub async fn poll_until_complete(
        pool: database::DatabasePool,
        job_id: uuid::Uuid,
        max_attempts: u32,
        initial_delay_ms: u64,
        timeout_seconds: u64,
    ) -> Result<JobStatusInfo, StatusPollerError> {
        let mut attempts = 0u32;
        let mut delay_ms = initial_delay_ms;

        let start_time = Utc::now();

        while attempts < max_attempts {
            attempts += 1;

            match Self::get_job_status(&pool, job_id).await {
                Ok(Some(status)) => match status.status.as_str() {
                    "completed" => return Ok(status),
                    "failed" | "cancelled" => {
                        return Err(StatusPollerError::CompletedWithStatus(status));
                    }
                    _ => {}
                },
                Ok(None) => return Err(StatusPollerError::JobNotFound),
                Err(e) => return Err(StatusPollerError::PollingError(e)),
            }

            // Check timeout
            if Utc::now() - start_time > chrono::Duration::seconds(timeout_seconds as i64) {
                return Err(StatusPollerError::Timeout);
            }

            // Sleep with exponential backoff
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
            delay_ms = (delay_ms * 2).min(30000); // Max 30 seconds
        }

        Err(StatusPollerError::MaxAttemptsExceeded)
    }

    /// Get latest job status
    pub async fn get_job_status(
        pool: &database::DatabasePool,
        job_id: uuid::Uuid,
    ) -> Result<Option<JobStatusInfo>, Box<dyn std::error::Error + Send + Sync>> {
        let row = sqlx::query_as::<_, JobStatusInfo>(
            r#"
            SELECT id, job_type, status, created_at, started_at, completed_at,
                   COALESCE(NULLIF(metadata->>'progress_percent', '')::int, 0) as progress_percent,
                   error_message
            FROM jobs
            WHERE id = $1
            "#,
        )
        .bind(job_id)
        .fetch_optional(pool.pool())
        .await?;

        Ok(row)
    }
}

/// Errors from status polling
#[derive(Debug)]
pub enum StatusPollerError {
    JobNotFound,
    MaxAttemptsExceeded,
    Timeout,
    CompletedWithStatus(JobStatusInfo),
    PollingError(Box<dyn std::error::Error + Send + Sync>),
}

impl std::fmt::Display for StatusPollerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StatusPollerError::JobNotFound => write!(f, "Job not found"),
            StatusPollerError::MaxAttemptsExceeded => {
                write!(f, "Maximum polling attempts exceeded")
            }
            StatusPollerError::Timeout => write!(f, "Polling timeout reached"),
            StatusPollerError::CompletedWithStatus(status) => {
                write!(
                    f,
                    "Job completed with status: {} - {}",
                    status.status,
                    status.error_message.as_deref().unwrap_or_default()
                )
            }
            StatusPollerError::PollingError(e) => write!(f, "Polling error: {}", e),
        }
    }
}

impl std::error::Error for StatusPollerError {}

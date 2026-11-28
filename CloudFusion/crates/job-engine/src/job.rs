//! Job definition and metadata.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Unique job identifier wrapper
pub type JobId = Uuid;

/// Type of job to execute
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobType {
    /// Transfer files between cloud storage and local
    Transfer,
    /// Synchronize directories across locations
    Sync,
    /// Create backup of data
    Backup,
    /// Clean up cache/storage
    Cleanup,
    /// Custom job type
    Custom(String),
}

impl std::fmt::Display for JobType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobType::Transfer => write!(f, "transfer"),
            JobType::Sync => write!(f, "sync"),
            JobType::Backup => write!(f, "backup"),
            JobType::Cleanup => write!(f, "cleanup"),
            JobType::Custom(s) => write!(f, "{}", s),
        }
    }
}

/// Metadata associated with a job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobMetadata {
    pub workspace_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub priority: i32,
    pub max_retries: u32,
    pub retry_delay_seconds: u64,
    pub timeout_seconds: u64,
    pub tags: Vec<String>,
}

impl Default for JobMetadata {
    fn default() -> Self {
        Self {
            workspace_id: None,
            user_id: None,
            priority: 5, // Medium priority by default
            max_retries: 3,
            retry_delay_seconds: 60,
            timeout_seconds: 3600, // 1 hour
            tags: vec![],
        }
    }
}

/// A job definition with its execution data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: JobId,
    pub job_type: JobType,
    pub payload: serde_json::Value,
    pub status: Status,
    pub metadata: JobMetadata,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub retry_count: u32,
}

impl Job {
    /// Create a new job with default metadata
    pub fn new(id: JobId, job_type: JobType, payload: serde_json::Value) -> Self {
        Self {
            id,
            job_type,
            payload,
            status: Status::Waiting,
            metadata: JobMetadata::default(),
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            error_message: None,
            retry_count: 0,
        }
    }

    /// Create a job with custom metadata
    pub fn with_metadata(
        id: JobId,
        job_type: JobType,
        payload: serde_json::Value,
        metadata: JobMetadata,
    ) -> Self {
        Self {
            id,
            job_type,
            payload,
            status: Status::Waiting,
            metadata,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            error_message: None,
            retry_count: 0,
        }
    }

    /// Start the job
    pub fn start(&mut self) {
        self.status = Status::Running;
        self.started_at = Some(Utc::now());
    }

    /// Mark job as completed successfully
    pub fn complete(&mut self) {
        self.status = Status::Completed;
        self.completed_at = Some(Utc::now());
    }

    /// Mark job as failed with error message
    pub fn fail(&mut self, error: &str) {
        self.error_message = Some(error.to_string());
        self.retry_count += 1;
        if self.retry_count < self.metadata.max_retries {
            self.status = Status::Waiting; // Queue for retry
        } else {
            self.status = Status::Failed;
        }
        self.completed_at = Some(Utc::now());
    }

    /// Check if job should be retried
    pub fn should_retry(&self) -> bool {
        self.retry_count < self.metadata.max_retries && self.status == Status::Waiting
    }
}

/// Job execution status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Job created, waiting to be picked up
    Waiting,
    /// Job currently being executed
    Running,
    /// Job completed successfully
    Completed,
    /// Job failed after all retries exhausted
    Failed,
    /// Job was cancelled by user
    Cancelled,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Status::Waiting => write!(f, "waiting"),
            Status::Running => write!(f, "running"),
            Status::Completed => write!(f, "completed"),
            Status::Failed => write!(f, "failed"),
            Status::Cancelled => write!(f, "cancelled"),
        }
    }
}

/// Database row representation of a job
#[derive(FromRow, Debug, Clone)]
pub struct JobRow {
    pub id: Uuid,
    pub job_type: String,
    pub payload: serde_json::Value,
    pub status: String,
    pub workspace_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub priority: i32,
    #[sqlx(try_from = "i32")]
    pub max_retries: u32,
    #[sqlx(try_from = "i64")]
    pub retry_delay_seconds: u64,
    #[sqlx(try_from = "i64")]
    pub timeout_seconds: u64,
    pub tags: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    #[sqlx(try_from = "i32")]
    pub retry_count: u32,
}

impl From<JobRow> for Job {
    fn from(row: JobRow) -> Self {
        let status = match row.status.as_str() {
            "waiting" => Status::Waiting,
            "running" => Status::Running,
            "completed" => Status::Completed,
            "failed" => Status::Failed,
            "cancelled" => Status::Cancelled,
            _ => Status::Waiting,
        };

        let tags = match serde_json::from_value::<Vec<String>>(row.tags) {
            Ok(t) => t,
            Err(_) => vec![],
        };

        Self {
            id: row.id,
            job_type: match row.job_type.as_str() {
                "transfer" => JobType::Transfer,
                "sync" => JobType::Sync,
                "backup" => JobType::Backup,
                "cleanup" => JobType::Cleanup,
                _ => JobType::Custom(row.job_type),
            },
            payload: row.payload,
            status,
            metadata: JobMetadata {
                workspace_id: row.workspace_id,
                user_id: row.user_id,
                priority: row.priority,
                max_retries: row.max_retries,
                retry_delay_seconds: row.retry_delay_seconds,
                timeout_seconds: row.timeout_seconds,
                tags,
            },
            created_at: row.created_at,
            started_at: row.started_at,
            completed_at: row.completed_at,
            error_message: row.error_message,
            retry_count: row.retry_count,
        }
    }
}

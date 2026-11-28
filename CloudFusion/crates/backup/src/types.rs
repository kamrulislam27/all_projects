//! Common types for backup operations.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Request to create a new backup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRequest {
    pub id: Uuid,
    pub job_id: Option<Uuid>, // Optional - creates one-off backup
    pub source_path: String,
    pub destination_provider: String,
    pub destination_path: String,
    pub compression: Option<String>,
    pub verify_after: bool,
}

impl BackupRequest {
    /// Create a new backup request
    pub fn new(
        id: Uuid,
        source_path: String,
        destination_provider: String,
        destination_path: String,
    ) -> Self {
        Self {
            id,
            job_id: None,
            source_path,
            destination_provider,
            destination_path,
            compression: Some("gzip".to_string()),
            verify_after: true,
        }
    }

    /// Set as part of scheduled job
    pub fn for_job(mut self, job_id: Uuid) -> Self {
        self.job_id = Some(job_id);
        self
    }
}

/// Current status of a backup operation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupStatus {
    /// Not yet started
    Pending,
    /// Building manifest
    Initializing,
    /// Reading source files
    Preparing,
    /// Compressing data
    Compressing,
    /// Uploading to destination
    Uploading,
    /// Verifying uploaded data
    Verifying,
    /// Completed successfully
    Completed,
    /// Failed with error
    Failed,
    /// Cancelled by user
    Cancelled,
}

impl std::fmt::Display for BackupStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackupStatus::Pending => write!(f, "pending"),
            BackupStatus::Initializing => write!(f, "initializing"),
            BackupStatus::Preparing => write!(f, "preparing"),
            BackupStatus::Compressing => write!(f, "compressing"),
            BackupStatus::Uploading => write!(f, "uploading"),
            BackupStatus::Verifying => write!(f, "verifying"),
            BackupStatus::Completed => write!(f, "completed"),
            BackupStatus::Failed => write!(f, "failed"),
            BackupStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}



/// Status of backup verification
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerifyStatus {
    NotStarted,
    InProgress,
    Success,
    Failure(String),
}

/// Detailed metadata for a backup operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupMetadata {
    pub version_id: String,
    pub size_bytes: u64,
    pub compressed_size_bytes: u64,
    pub compression_ratio: f32,
    pub file_count: u32,
    pub directories_count: u32,
    pub checksum_algorithm: Option<String>,
    pub checksum_value: Option<String>,
    pub verified: bool,
}

impl BackupMetadata {
    /// Create new backup metadata with calculated compression ratio
    pub fn new(
        version_id: String,
        size_bytes: u64,
        compressed_size_bytes: u64,
        file_count: u32,
        directories_count: u32,
    ) -> Self {
        let compression_ratio = if size_bytes > 0 {
            compressed_size_bytes as f32 / size_bytes as f32
        } else {
            1.0
        };

        Self {
            version_id,
            size_bytes,
            compressed_size_bytes,
            compression_ratio,
            file_count,
            directories_count,
            checksum_algorithm: None,
            checksum_value: None,
            verified: false,
        }
    }

    /// Set checksum information
    pub fn with_checksum(mut self, algorithm: String, value: String) -> Self {
        self.checksum_algorithm = Some(algorithm);
        self.checksum_value = Some(value);
        self
    }

    /// Mark as verified
    pub fn marked_verified(mut self) -> Self {
        self.verified = true;
        self
    }

    /// Get human-readable size format
    pub fn format_size(&self, bytes: u64) -> String {
        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;

        if bytes >= GB {
            format!("{:.2} GB", bytes as f64 / GB as f64)
        } else if bytes >= MB {
            format!("{:.2} MB", bytes as f64 / MB as f64)
        } else if bytes >= KB {
            format!("{:.2} KB", bytes as f64 / KB as f64)
        } else {
            format!("{} bytes", bytes)
        }
    }

    /// Get compression savings in bytes
    pub fn bytes_saved(&self) -> u64 {
        self.size_bytes.saturating_sub(self.compressed_size_bytes)
    }

    /// Get compression percentage saved
    pub fn save_percentage(&self) -> f32 {
        if self.size_bytes == 0 {
            0.0
        } else {
            ((self.size_bytes - self.compressed_size_bytes) as f32 / self.size_bytes as f32) * 100.0
        }
    }
}

/// Complete backup information with history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    pub id: Uuid,
    pub job_id: Uuid,
    pub version_id: String,
    pub status: BackupStatus,
    pub source_path: String,
    pub destination_path: String,
    pub metadata: Option<BackupMetadata>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_seconds: Option<f64>,
    pub error_message: Option<String>,
}

impl BackupInfo {
    /// Create new backup info with pending status
    pub fn new(id: Uuid, job_id: Uuid, version_id: String) -> Self {
        Self {
            id,
            job_id,
            version_id,
            status: BackupStatus::Pending,
            source_path: String::new(),
            destination_path: String::new(),
            metadata: None,
            started_at: Utc::now(),
            completed_at: None,
            duration_seconds: None,
            error_message: None,
        }
    }

    /// Update status
    pub fn with_status(mut self, status: BackupStatus) -> Self {
        self.status = status;
        self
    }

    /// Set completion details
    pub fn completed(self, duration_seconds: f64, metadata: BackupMetadata) -> Self {
        Self {
            version_id: metadata.version_id.clone(),
            metadata: Some(metadata),
            started_at: self.started_at,
            completed_at: Some(Utc::now()),
            duration_seconds: Some(duration_seconds),
            ..self
        }
    }

    /// Set failure details
    pub fn failed(mut self, error: String) -> Self {
        self.status = BackupStatus::Failed;
        self.error_message = Some(error);
        self.completed_at = Some(Utc::now());
        self.duration_seconds = Some(0.0);
        self
    }

    /// Calculate actual duration from timestamps
    pub fn actual_duration(&self) -> Option<f64> {
        self.completed_at.map(|completed| {
            completed.signed_duration_since(self.started_at).num_seconds() as f64
        })
    }

    /// Get display duration string
    pub fn display_duration(&self) -> String {
        match self.duration_seconds {
            Some(secs) => format!("{:.1}s", secs),
            None => match self.actual_duration() {
                Some(secs) => format!("{:.1}s", secs),
                None => "running...".to_string(),
            },
        }
    }
}

/// Database row for backup info query
#[derive(FromRow, Debug, Clone)]
pub struct BackupInfoRow {
    pub id: Uuid,
    pub job_id: Uuid,
    pub version_id: String,
    pub status: String,
    pub source_path: String,
    pub destination_path: String,
    #[sqlx(try_from = "i64")]
    pub size_bytes: u64,
    #[sqlx(try_from = "i64")]
    pub compressed_size_bytes: u64,
    #[sqlx(try_from = "i32")]
    pub file_count: u32,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
}

impl From<BackupInfoRow> for BackupInfo {
    fn from(row: BackupInfoRow) -> Self {
        let status = match row.status.as_str() {
            "pending" => BackupStatus::Pending,
            "initializing" => BackupStatus::Initializing,
            "preparing" => BackupStatus::Preparing,
            "compressing" => BackupStatus::Compressing,
            "uploading" => BackupStatus::Uploading,
            "verifying" => BackupStatus::Verifying,
            "completed" => BackupStatus::Completed,
            "failed" => BackupStatus::Failed,
            "cancelled" => BackupStatus::Cancelled,
            _ => BackupStatus::Pending,
        };

        Self {
            id: row.id,
            job_id: row.job_id,
            version_id: row.version_id.clone(),
            status,
            source_path: row.source_path,
            destination_path: row.destination_path,
            metadata: Some(BackupMetadata::new(
                row.version_id,
                row.size_bytes,
                row.compressed_size_bytes,
                row.file_count,
                0, // directories not tracked in simplified model
            )),
            started_at: row.started_at,
            completed_at: row.completed_at,
            duration_seconds: None,
            error_message: row.error_message,
        }
    }
}

/// Statistics summary for backups
#[derive(Debug, Clone)]
pub struct BackupStats {
    pub total_backups: i64,
    pub successful_backups: i64,
    pub failed_backups: i64,
    pub pending_backups: i64,
    pub total_size_bytes: u64,
    pub average_success_rate: f32,
}

impl From<(i64, i64, i64, i64, u64, f32)> for BackupStats {
    fn from((total, successful, failed, pending, total_size, success_rate): (i64, i64, i64, i64, u64, f32)) -> Self {
        Self {
            total_backups: total,
            successful_backups: successful,
            failed_backups: failed,
            pending_backups: pending,
            total_size_bytes: total_size,
            average_success_rate: success_rate,
        }
    }
}

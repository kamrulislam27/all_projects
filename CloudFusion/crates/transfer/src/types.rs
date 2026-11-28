//! Transfer types and data structures.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Provider type identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderType {
    Custom(String),
    GoogleDrive,
    OneDrive,
    Dropbox,
    WebDAV,
    S3,
    AzureBlob,
    Local,
    Rclone,
}

impl std::fmt::Display for ProviderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProviderType::GoogleDrive => write!(f, "google_drive"),
            ProviderType::OneDrive => write!(f, "onedrive"),
            ProviderType::Dropbox => write!(f, "dropbox"),
            ProviderType::WebDAV => write!(f, "webdav"),
            ProviderType::S3 => write!(f, "s3"),
            ProviderType::AzureBlob => write!(f, "azure_blob"),
            ProviderType::Local => write!(f, "local"),
            ProviderType::Rclone => write!(f, "rclone"),
            ProviderType::Custom(s) => write!(f, "{}", s),
        }
    }
}

/// File item in a directory listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub is_directory: bool,
    pub modified_at: DateTime<Utc>,
    pub metadata: std::collections::HashMap<String, serde_json::Value>,
}

/// Transfer request specifying source and destination
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRequest {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub user_id: Option<Uuid>,
    pub source: TransferLocation,
    pub destination: TransferLocation,
    pub options: TransferOptions,
}

impl TransferRequest {
    pub fn new(
        id: Uuid,
        workspace_id: Uuid,
        source: TransferLocation,
        destination: TransferLocation,
    ) -> Self {
        Self {
            id,
            workspace_id,
            user_id: None,
            source,
            destination,
            options: TransferOptions::default(),
        }
    }

    pub fn with_user(mut self, user_id: Uuid) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_options(mut self, options: TransferOptions) -> Self {
        self.options = options;
        self
    }
}

/// Source or destination location for transfer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferLocation {
    pub provider: ProviderType,
    pub path: String,
    pub account_id: Option<Uuid>, // For cloud providers
    pub extra_config: std::collections::HashMap<String, serde_json::Value>,
}

/// Transfer options and preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferOptions {
    pub recursive: bool,
    pub overwrite: bool,
    pub skip_existing: bool,
    pub checksum_verify: bool,
    pub compression: Option<String>,
    pub max_speed_mbps: Option<f64>,
    pub parallel_transfers: u32,
    pub retry_count: u32,
    pub delete_source_after: bool,
}

impl Default for TransferOptions {
    fn default() -> Self {
        Self {
            recursive: true,
            overwrite: false,
            skip_existing: false,
            checksum_verify: false,
            compression: None,
            max_speed_mbps: None,
            parallel_transfers: 4,
            retry_count: 3,
            delete_source_after: false,
        }
    }
}

impl TransferOptions {
    pub fn recursive(mut self) -> Self {
        self.recursive = true;
        self
    }

    pub fn overwrite(mut self) -> Self {
        self.overwrite = true;
        self
    }

    pub fn skip_existing(mut self) -> Self {
        self.skip_existing = true;
        self
    }

    pub fn with_checksum(mut self, verify: bool) -> Self {
        self.checksum_verify = verify;
        self
    }

    pub fn with_compression(mut self, format: String) -> Self {
        self.compression = Some(format);
        self
    }

    pub fn with_max_speed(mut self, speed_mbps: f64) -> Self {
        self.max_speed_mbps = Some(speed_mbps);
        self
    }

    pub fn with_parallel(mut self, count: u32) -> Self {
        self.parallel_transfers = count;
        self
    }
}

/// Current status of a transfer operation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferStatus {
    Waiting,
    Queued,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl std::fmt::Display for TransferStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransferStatus::Waiting => write!(f, "waiting"),
            TransferStatus::Queued => write!(f, "queued"),
            TransferStatus::Running => write!(f, "running"),
            TransferStatus::Paused => write!(f, "paused"),
            TransferStatus::Completed => write!(f, "completed"),
            TransferStatus::Failed => write!(f, "failed"),
            TransferStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

/// Detailed transfer result with statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferResult {
    pub success: bool,
    pub bytes_transferred: u64,
    pub files_processed: u32,
    pub files_skipped: u32,
    pub files_failed: u32,
    pub duration_seconds: f64,
    pub error_message: Option<String>,
    pub checksum_verified: bool,
}

/// Metadata for a transfer operation
#[derive(Debug, Clone)]
pub struct TransferMetadata {
    pub progress_percent: i32,
    pub bytes_transferred: u64,
    pub total_bytes: u64,
    pub current_file: Option<String>,
    pub estimated_time_remaining_seconds: Option<u64>,
}

/// Database row for transfer operations
#[derive(FromRow, Debug, Clone)]
pub struct TransferJobRow {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub user_id: Option<Uuid>,
    pub source_provider: String,
    pub source_path: String,
    pub dest_provider: String,
    pub dest_path: String,
    pub status: String,
    pub options_json: serde_json::Value,
    pub progress_percent: i32,
    pub bytes_transferred: u64,
    pub files_processed: u32,
    pub total_duration_ms: i64,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl From<TransferJobRow> for TransferRequest {
    fn from(row: TransferJobRow) -> Self {
        let source_provider = match row.source_provider.as_str() {
            "google_drive" => ProviderType::GoogleDrive,
            "onedrive" => ProviderType::OneDrive,
            "dropbox" => ProviderType::Dropbox,
            "webdav" => ProviderType::WebDAV,
            "s3" => ProviderType::S3,
            "azure_blob" => ProviderType::AzureBlob,
            "local" => ProviderType::Local,
            "rclone" => ProviderType::Rclone,
            _ => ProviderType::Custom(row.source_provider),
        };

        let dest_provider = match row.dest_provider.as_str() {
            "google_drive" => ProviderType::GoogleDrive,
            "onedrive" => ProviderType::OneDrive,
            "dropbox" => ProviderType::Dropbox,
            "webdav" => ProviderType::WebDAV,
            "s3" => ProviderType::S3,
            "azure_blob" => ProviderType::AzureBlob,
            "local" => ProviderType::Local,
            "rclone" => ProviderType::Rclone,
            _ => ProviderType::Custom(row.dest_provider),
        };

        let options = serde_json::from_value(row.options_json).unwrap_or_default();

        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            user_id: row.user_id,
            source: TransferLocation {
                provider: source_provider,
                path: row.source_path,
                account_id: None,
                extra_config: std::collections::HashMap::new(),
            },
            destination: TransferLocation {
                provider: dest_provider,
                path: row.dest_path,
                account_id: None,
                extra_config: std::collections::HashMap::new(),
            },
            options,
        }
    }
}

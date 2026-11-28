//! Synchronization state management.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Current status of a sync operation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    /// Sync not yet started
    Idle,
    /// Scanning files for comparison
    Scanning,
    /// Resolving conflicts
    ResolvingConflicts,
    /// Files being synchronized
    Syncing,
    /// Paused by user
    Paused,
    /// Completed successfully
    Completed,
    /// Failed with error
    Failed,
}

impl std::fmt::Display for SyncStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncStatus::Idle => write!(f, "idle"),
            SyncStatus::Scanning => write!(f, "scanning"),
            SyncStatus::ResolvingConflicts => write!(f, "resolving_conflicts"),
            SyncStatus::Syncing => write!(f, "syncing"),
            SyncStatus::Paused => write!(f, "paused"),
            SyncStatus::Completed => write!(f, "completed"),
            SyncStatus::Failed => write!(f, "failed"),
        }
    }
}

/// Current sync state for a workspace/folder pair
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncState {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub source_path: String,
    pub dest_path: String,
    pub provider: String,
    pub status: SyncStatus,
    pub last_scan_time: Option<DateTime<Utc>>,
    pub files_scanned: u32,
    pub files_to_sync: u32,
    pub files_synced: u32,
    pub conflicts_detected: u32,
    pub errors: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_error: Option<String>,
}

impl SyncState {
    /// Create a new idle sync state
    pub fn new(id: Uuid, workspace_id: Uuid, name: String) -> Self {
        Self {
            id,
            workspace_id,
            name,
            source_path: String::new(),
            dest_path: String::new(),
            provider: String::new(),
            status: SyncStatus::Idle,
            last_scan_time: None,
            files_scanned: 0,
            files_to_sync: 0,
            files_synced: 0,
            conflicts_detected: 0,
            errors: 0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            last_error: None,
        }
    }

    /// Start scanning
    pub fn start_scanning(
        &mut self,
        source_path: String,
        dest_path: String,
        provider: String,
    ) {
        self.status = SyncStatus::Scanning;
        self.source_path = source_path;
        self.dest_path = dest_path;
        self.provider = provider;
        self.last_scan_time = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Update scan progress
    pub fn update_scan_progress(&mut self, scanned: u32, to_sync: u32) {
        self.files_scanned = scanned;
        self.files_to_sync = to_sync;
        self.updated_at = Utc::now();
    }

    /// Record a conflict
    pub fn record_conflict(&mut self) {
        self.conflicts_detected += 1;
        self.updated_at = Utc::now();
    }

    /// Update sync progress
    pub fn update_sync_progress(&mut self, synced: u32) {
        self.files_synced = synced;
        self.updated_at = Utc::now();
    }

    /// Mark as completed
    pub fn complete(&mut self) {
        self.status = SyncStatus::Completed;
        self.last_scan_time = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Mark as failed with error
    pub fn fail(&mut self, error: String) {
        self.status = SyncStatus::Failed;
        self.last_error = Some(error);
        self.updated_at = Utc::now();
    }

    /// Pause sync
    pub fn pause(&mut self) {
        self.status = SyncStatus::Paused;
        self.updated_at = Utc::now();
    }

    /// Resume from paused state
    pub fn resume(&mut self) {
        if self.status == SyncStatus::Paused {
            self.status = SyncStatus::Syncing;
            self.updated_at = Utc::now();
        }
    }
}

/// Database row representation of sync state
#[derive(FromRow, Debug, Clone)]
pub struct SyncStateRow {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub source_path: String,
    pub dest_path: String,
    pub provider: String,
    pub status: String,
    pub last_scan_time: Option<DateTime<Utc>>,
    pub files_scanned: u32,
    pub files_to_sync: u32,
    pub files_synced: u32,
    pub conflicts_detected: u32,
    pub errors: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_error: Option<String>,
}

impl From<SyncStateRow> for SyncState {
    fn from(row: SyncStateRow) -> Self {
        let status = match row.status.as_str() {
            "idle" => SyncStatus::Idle,
            "scanning" => SyncStatus::Scanning,
            "resolving_conflicts" => SyncStatus::ResolvingConflicts,
            "syncing" => SyncStatus::Syncing,
            "paused" => SyncStatus::Paused,
            "completed" => SyncStatus::Completed,
            "failed" => SyncStatus::Failed,
            _ => SyncStatus::Idle,
        };

        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            name: row.name,
            source_path: row.source_path,
            dest_path: row.dest_path,
            provider: row.provider,
            status,
            last_scan_time: row.last_scan_time,
            files_scanned: row.files_scanned,
            files_to_sync: row.files_to_sync,
            files_synced: row.files_synced,
            conflicts_detected: row.conflicts_detected,
            errors: row.errors,
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_error: row.last_error,
        }
    }
}

/// Sync statistics summary
#[derive(Debug, Clone)]
pub struct SyncStats {
    pub total_syncs: i64,
    pub active_syncs: i64,
    pub completed_today: i64,
    pub failed_this_month: i64,
    pub average_files_per_sync: f64,
}

/// Database row for sync stats query
#[derive(sqlx::FromRow, Debug)]
pub struct SyncStatsRow {
    total_syncs: i32,
    active_syncs: i32,
    completed_today: i32,
    failed_this_month: i32,
    avg_files_per_sync: f64,
}

impl From<SyncStatsRow> for SyncStats {
    fn from(row: SyncStatsRow) -> Self {
        Self {
            total_syncs: row.total_syncs as i64,
            active_syncs: row.active_syncs as i64,
            completed_today: row.completed_today as i64,
            failed_this_month: row.failed_this_month as i64,
            average_files_per_sync: row.avg_files_per_sync,
        }
    }
}

//! Backup version management.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Strategy for naming and numbering backup versions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VersionStrategy {
    /// Incremental version number: backup-1, backup-2, etc.
    Sequential,
    /// ISO timestamp format: 2024-01-15T02-00-00Z
    Timestamped,
    /// Combined with description: 2024-01-15_daily
    Hybrid(String),
}

impl std::fmt::Display for VersionStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VersionStrategy::Sequential => write!(f, "sequential"),
            VersionStrategy::Timestamped => write!(f, "timestamped"),
            VersionStrategy::Hybrid(suffix) => write!(f, "hybrid({})", suffix),
        }
    }
}

impl Default for VersionStrategy {
    fn default() -> Self {
        Self::Timestamped
    }
}

/// Version manager handles version naming and retrieval
pub struct VersionManager {
    strategy: VersionStrategy,
}

impl VersionManager {
    /// Create a new version manager with specified strategy
    pub fn new(strategy: VersionStrategy) -> Self {
        Self { strategy }
    }

    /// Generate version identifier for a backup
    pub fn generate_version_id(&self, timestamp: DateTime<Utc>) -> String {
        match &self.strategy {
            VersionStrategy::Sequential => {
                format!("backup-{}", timestamp.timestamp())
            }
            VersionStrategy::Timestamped => {
                timestamp.format("%Y%m%dT%H%M%SZ").to_string()
            }
            VersionStrategy::Hybrid(suffix) => {
                format!(
                    "{}_{}_{}",
                    timestamp.format("%Y%m%d"),
                    suffix,
                    Uuid::new_v4().simple()
                )
            }
        }
    }

    /// Parse version identifier to extract creation time if possible
    pub fn parse_version_time(&self, version_id: &str) -> Option<DateTime<Utc>> {
        match &self.strategy {
            VersionStrategy::Sequential => {
                // Extract timestamp from "backup-{timestamp}"
                version_id.strip_prefix("backup-")
                    .and_then(|ts| ts.parse::<i64>().ok())
                    .map(|ts| DateTime::from_timestamp(ts, 0).unwrap_or_default())
            }
            VersionStrategy::Timestamped => {
                DateTime::parse_from_str(version_id, "%Y%m%dT%H%M%SZ")
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            }
            VersionStrategy::Hybrid(_) => {
                // Try to extract date from "YYYYMMDD_description_..."
                version_id.split('_').next().and_then(|date_str| {
                    chrono::NaiveDate::parse_from_str(date_str, "%Y%m%d")
                        .ok()
                        .map(|nd| nd.and_hms_opt(0, 0, 0).unwrap_or_default())
                        .map(|dt| dt.and_utc())
                })
            }
        }
    }

    /// Get list of existing versions for a backup job
    pub async fn list_versions(&self, _backup_job_id: Uuid) -> Result<Vec<BackupVersionInfo>, String> {
        // Implementation would query database
        Ok(Vec::new())
    }

    /// Create next version identifier
    pub async fn next_version_id(
        &self,
        backup_job_id: Uuid,
    ) -> Result<String, String> {
        match &self.strategy {
            VersionStrategy::Sequential => {
                let current = self.get_current_version_count(backup_job_id).await;
                Ok(format!("backup-{}", current + 1))
            }
            _ => Ok(self.generate_version_id(Utc::now())),
        }
    }

    /// Get count of existing versions (for sequential strategy)
    async fn get_current_version_count(&self, _backup_job_id: Uuid) -> u64 {
        // Implementation would query database for max version number
        0
    }

    /// Generate version name with timestamp suffix
    pub fn generate_named_version(
        &self,
        base_name: &str,
        timestamp: DateTime<Utc>,
    ) -> String {
        format!(
            "{}_{}",
            base_name,
            self.generate_version_id(timestamp)
        )
    }
}

impl Default for VersionManager {
    fn default() -> Self {
        Self::new(VersionStrategy::default())
    }
}

/// Information about a backup version
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BackupVersionInfo {
    pub id: Uuid,
    pub version_id: String,
    pub size_bytes: u64,
    pub checksum: Option<String>,
    created_at: DateTime<Utc>,
    is_verified: bool,
}

impl std::fmt::Display for BackupVersionInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} ({:.2} MB) - {}",
            self.version_id,
            self.size_bytes as f64 / 1_000_000.0,
            if self.is_verified { "verified" } else { "unverified" }
        )
    }
}

/// Version history for a backup job
#[derive(Debug, Clone)]
pub struct VersionHistory {
    pub backup_job_id: Uuid,
    pub versions: Vec<BackupVersionInfo>,
    pub latest_version: Option<BackupVersionInfo>,
}

impl VersionHistory {
    /// Create new version history
    pub fn new(backup_job_id: Uuid, versions: Vec<BackupVersionInfo>) -> Self {
        let latest = versions.iter().max_by_key(|v| v.created_at).cloned();

        Self {
            backup_job_id,
            versions,
            latest_version: latest,
        }
    }

    /// Get count of verified backups
    pub fn verified_count(&self) -> usize {
        self.versions.iter().filter(|v| v.is_verified).count()
    }

    /// Get total size of all versions
    pub fn total_size(&self) -> u64 {
        self.versions.iter().map(|v| v.size_bytes).sum()
    }

    /// Get oldest version
    pub fn oldest_version(&self) -> Option<&BackupVersionInfo> {
        self.versions.iter().min_by_key(|v| v.created_at)
    }

    /// Check if backups are being retained within policy limits
    pub fn retention_within_limits(
        &self,
        max_versions: u32,
        max_size_bytes: u64,
    ) -> bool {
        self.versions.len() as u32 <= max_versions && self.total_size() <= max_size_bytes
    }
}

/// Version comparison for ordering
pub fn compare_versions(
    v1: &BackupVersionInfo,
    v2: &BackupVersionInfo,
) -> std::cmp::Ordering {
    // Newer versions first by default
    v2.created_at.cmp(&v1.created_at)
}

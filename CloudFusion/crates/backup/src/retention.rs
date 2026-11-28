//! Backup retention policies for automatic cleanup.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Retention policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionPolicy {
    /// Minimum number of versions to always keep
    pub minimum_versions: u32,
    /// Number of daily backups to retain
    pub days_to_keep_daily: i64,
    /// Number of weekly backups to retain
    pub weeks_to_keep_weekly: i32,
    /// Number of monthly backups to retain
    pub months_to_keep_monthly: i32,
    /// Maximum total size allowed (0 = unlimited)
    pub max_total_size_bytes: u64,
}

impl Default for RetentionPolicy {
    fn default() -> Self {
        Self {
            minimum_versions: 3, // Always keep at least 3 versions
            days_to_keep_daily: 7, // Keep 7 days of daily backups
            weeks_to_keep_weekly: 4, // Keep 4 weeks of weekly backups
            months_to_keep_monthly: 12, // Keep 12 months of monthly backups
            max_total_size_bytes: 0, // No size limit by default
        }
    }
}

impl RetentionPolicy {
    /// Create a retention policy for long-term archival
    pub fn archival() -> Self {
        Self {
            minimum_versions: 10,
            days_to_keep_daily: 30,
            weeks_to_keep_weekly: 12,
            months_to_keep_monthly: 60, // 5 years of monthly backups
            max_total_size_bytes: 0,
        }
    }

    /// Create a retention policy for short-term testing
    pub fn test() -> Self {
        Self {
            minimum_versions: 2,
            days_to_keep_daily: 3,
            weeks_to_keep_weekly: 1,
            months_to_keep_monthly: 1,
            max_total_size_bytes: 10_737_418_240, // 10 GB limit
        }
    }

    /// Calculate days to keep based on backup type
    pub fn days_to_keep(&self, backup_type: BackupType) -> i64 {
        match backup_type {
            BackupType::Daily => self.days_to_keep_daily,
            BackupType::Weekly => (self.weeks_to_keep_weekly as i64) * 7,
            BackupType::Monthly => (self.months_to_keep_monthly as i64) * 30,
        }
    }
}

/// Type of backup based on retention schedule
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupType {
    Daily,
    Weekly,
    Monthly,
}

impl std::fmt::Display for BackupType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackupType::Daily => write!(f, "daily"),
            BackupType::Weekly => write!(f, "weekly"),
            BackupType::Monthly => write!(f, "monthly"),
        }
    }
}

/// Backup version for retention calculation
#[derive(Debug, Clone, FromRow)]
pub struct BackupVersion {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub size_bytes: u64,
    pub is_verified: bool,
    pub backup_type: String,
}

/// Result of retention policy evaluation
#[derive(Debug, Clone)]
pub struct RetentionResult {
    /// Backups that should be kept according to policy
    pub keep: Vec<BackupVersion>,
    /// Backups marked for deletion
    pub delete: Vec<BackupVersion>,
    /// Total size that would be freed by deletion
    pub bytes_freed: u64,
}

impl RetentionResult {
    /// Create a new retention result
    pub fn new(keep: Vec<BackupVersion>, delete: Vec<BackupVersion>) -> Self {
        let bytes_freed: u64 = delete.iter().map(|v| v.size_bytes).sum();

        Self {
            keep,
            delete,
            bytes_freed,
        }
    }

    /// Check if there are any deletions required
    pub fn requires_cleanup(&self) -> bool {
        !self.delete.is_empty()
    }

    /// Get total size of backups to keep
    pub fn total_keep_size(&self) -> u64 {
        self.keep.iter().map(|v| v.size_bytes).sum()
    }
}

/// Calculator for determining which backups to retain
pub struct RetentionCalculator;

impl RetentionCalculator {
    /// Apply retention policy and return result
    pub fn apply(policy: &RetentionPolicy, versions: Vec<BackupVersion>) -> RetentionResult {
        let now = Utc::now();
        let mut keep = Vec::new();
        let mut delete = Vec::new();

        // Sort by creation date (oldest first)
        let mut sorted = versions;
        sorted.sort_by(|a, b| a.created_at.cmp(&b.created_at));

        let mut current_version_count = 0u32;

        for version in sorted {
            let age_days = now.date_naive().signed_duration_since(version.created_at.date_naive()).num_days();

            if Self::should_keep_version(&version, &age_days, policy) && current_version_count < policy.minimum_versions {
                keep.push(version);
                current_version_count += 1;
            } else if Self::should_keep_old(&version, &age_days, policy) {
                keep.push(version);
            } else {
                delete.push(version);
            }
        }

        // Ensure minimum versions are kept even from recent backups
        if keep.len() < policy.minimum_versions as usize && !delete.is_empty() {
            let needed = policy.minimum_versions as usize - keep.len();
            let mut last_keep: Vec<BackupVersion> = Vec::new();
            let mut remaining_delete: Vec<BackupVersion> = Vec::new();

            for v in delete.drain(..) {
                if last_keep.len() < needed {
                    last_keep.push(v);
                } else {
                    remaining_delete.push(v);
                }
            }

            keep.extend(last_keep.into_iter().rev());
            delete = remaining_delete;
        }

        // Enforce max size constraint
        if policy.max_total_size_bytes > 0 {
            let current_total: u64 = keep.iter().map(|v| v.size_bytes).sum();
            if current_total > policy.max_total_size_bytes {
                let excess = current_total - policy.max_total_size_bytes;
                // Remove oldest until within limit
                keep.retain_mut(|v| {
                    if excess >= v.size_bytes {
                        delete.push(v.clone());
                        false
                    } else {
                        true
                    }
                });
            }
        }

        RetentionResult::new(keep, delete)
    }

    /// Check if version should be kept based on minimum count
    fn should_keep_version(
        version: &BackupVersion,
        age_days: &i64,
        policy: &RetentionPolicy,
    ) -> bool {
        // Very recent backups (within 1 day) always considered for retention
        *age_days < 1 || Self::should_keep_old(version, age_days, policy)
    }

    /// Check if old backup should be kept based on policy
    fn should_keep_old(
        _version: &BackupVersion,
        age_days: &i64,
        policy: &RetentionPolicy,
    ) -> bool {
        let _backup_type = BackupType::Daily; // Default for calculation

        match policy.days_to_keep_daily.cmp(&age_days) {
            std::cmp::Ordering::Greater => false, // Too old for daily retention
            _ => true, // Within daily window or just expired
        }
    }
}

/// Database row for retention stats query
#[derive(sqlx::FromRow, Debug)]
pub struct RetentionStatsRow {
    total_versions: i32,
    verified_count: i32,
    total_size_bytes: u64,
    oldest_backup_days_old: i64,
}

/// Overall retention statistics
#[derive(Debug, Clone)]
pub struct RetentionStats {
    pub total_versions: i64,
    pub verified_count: i64,
    pub total_size_bytes: u64,
    pub oldest_backup_age_days: i64,
}

impl From<RetentionStatsRow> for RetentionStats {
    fn from(row: RetentionStatsRow) -> Self {
        Self {
            total_versions: row.total_versions as i64,
            verified_count: row.verified_count as i64,
            total_size_bytes: row.total_size_bytes,
            oldest_backup_age_days: row.oldest_backup_days_old,
        }
    }
}

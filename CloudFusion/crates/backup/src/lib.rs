//! Backup engine for CloudFusion - Scheduled backups with versioning.

pub mod error;
pub mod backup_job;
pub mod retention;
pub mod versioning;
pub mod types;

pub use error::BackupError;
pub use backup_job::{BackupJob, BackupJobBuilder};
pub use retention::{RetentionPolicy, RetentionCalculator};
pub use versioning::{VersionStrategy, VersionManager};
pub use types::{BackupRequest, BackupStatus, BackupMetadata, BackupInfo};

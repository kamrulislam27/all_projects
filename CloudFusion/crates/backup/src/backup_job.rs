//! Backup job definition and management.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// A backup job configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupJob {
    pub id: Uuid,
    pub name: String,
    pub source_path: String,
    pub destination_provider: String,
    pub destination_path: String,
    pub schedule: Option<Schedule>,
    pub compression: CompressionStrategy,
    pub verification: VerificationSettings,
    pub encryption: EncryptionSettings,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl BackupJob {
    /// Create a new backup job
    pub fn new(
        id: Uuid,
        name: String,
        source_path: String,
        destination_provider: String,
        destination_path: String,
    ) -> Self {
        Self {
            id,
            name,
            source_path,
            destination_provider,
            destination_path,
            schedule: None,
            compression: CompressionStrategy::default(),
            verification: VerificationSettings::default(),
            encryption: EncryptionSettings::default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// Set a schedule for this backup job
    pub fn with_schedule(mut self, schedule: Schedule) -> Self {
        self.schedule = Some(schedule);
        self
    }

    /// Set compression strategy
    pub fn with_compression(mut self, strategy: CompressionStrategy) -> Self {
        self.compression = strategy;
        self
    }

    /// Enable verification after backup
    pub fn with_verification(mut self, verify: bool) -> Self {
        self.verification.enabled = verify;
        self
    }
}

/// Backup schedule specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    /// How often to run (daily, weekly, monthly, or cron expression)
    pub frequency: ScheduleFrequency,
    /// Specific time for backup (if applicable)
    pub time_of_day: Option<TimeOfDay>,
    /// Backup window end (backup must complete by this time)
    pub window_end: Option<DateTime<Utc>>,
}

/// Frequency of backup execution
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleFrequency {
    Daily,
    Weekly,
    Monthly,
    Cron(String), // Custom cron expression
}

impl std::fmt::Display for ScheduleFrequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScheduleFrequency::Daily => write!(f, "daily"),
            ScheduleFrequency::Weekly => write!(f, "weekly"),
            ScheduleFrequency::Monthly => write!(f, "monthly"),
            ScheduleFrequency::Cron(expr) => write!(f, "{}", expr),
        }
    }
}

/// Time of day specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeOfDay {
    pub hour: u32,
    pub minute: u32,
}

impl TimeOfDay {
    /// Create a new time of day (default: midnight)
    pub fn new(hour: u32, minute: u32) -> Self {
        Self { hour, minute }
    }

    /// Midnight
    pub fn midnight() -> Self {
        Self::new(0, 0)
    }

    /// Noon
    pub fn noon() -> Self {
        Self::new(12, 0)
    }

    /// Create a time from cron hour/minute
    pub fn from_cron(hour: u32, minute: u32) -> Self {
        Self { hour, minute }
    }
}

/// Compression strategy for backups
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompressionStrategy {
    None,
    Gzip,
    Zstd,
    Bzip2,
    Lz4,
}

impl Default for CompressionStrategy {
    fn default() -> Self {
        Self::Gzip
    }
}

impl std::fmt::Display for CompressionStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompressionStrategy::None => write!(f, "none"),
            CompressionStrategy::Gzip => write!(f, "gzip"),
            CompressionStrategy::Zstd => write!(f, "zstd"),
            CompressionStrategy::Bzip2 => write!(f, "bzip2"),
            CompressionStrategy::Lz4 => write!(f, "lz4"),
        }
    }
}

/// Verification settings for backups
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationSettings {
    pub enabled: bool,
    pub verify_type: VerificationType,
    pub auto_repair: bool,
}

impl Default for VerificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            verify_type: VerificationType::Checksum,
            auto_repair: false,
        }
    }
}

/// Type of verification to perform
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationType {
    Checksum, // Verify file checksums match
    Full,     // Complete read verification
}

/// Encryption settings for backups at rest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionSettings {
    pub enabled: bool,
    pub algorithm: EncryptionAlgorithm,
    pub key_rotation_days: Option<u32>,
}

impl Default for EncryptionSettings {
    fn default() -> Self {
        Self {
            enabled: false, // Disabled by default
            algorithm: EncryptionAlgorithm::Aes256Gcm,
            key_rotation_days: Some(90),
        }
    }
}

/// Encryption algorithms supported
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EncryptionAlgorithm {
    Aes256Gcm, // AES-256-GCM authenticated encryption
    XChaCha20Poly1305, // Modern alternative
}

impl std::fmt::Display for EncryptionAlgorithm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EncryptionAlgorithm::Aes256Gcm => write!(f, "aes-256-gcm"),
            EncryptionAlgorithm::XChaCha20Poly1305 => write!(f, "xchacha20-poly1305"),
        }
    }
}

/// Backup job builder for fluent configuration
pub struct BackupJobBuilder {
    id: Uuid,
    name: String,
    source_path: String,
    destination_provider: String,
    destination_path: String,
}

impl BackupJobBuilder {
    /// Create a new backup job builder
    pub fn new(
        id: Uuid,
        name: String,
        source_path: String,
        destination_provider: String,
        destination_path: String,
    ) -> Self {
        Self {
            id,
            name,
            source_path,
            destination_provider,
            destination_path,
        }
    }

    /// Set daily schedule at specified time
    pub fn with_daily_schedule(self, hour: u32, minute: u32) -> BackupJob {
        let schedule = Schedule {
            frequency: ScheduleFrequency::Daily,
            time_of_day: Some(TimeOfDay::new(hour, minute)),
            window_end: None,
        };

        BackupJob {
            id: self.id,
            name: self.name,
            source_path: self.source_path,
            destination_provider: self.destination_provider,
            destination_path: self.destination_path,
            schedule: Some(schedule),
            compression: CompressionStrategy::Gzip,
            verification: VerificationSettings { enabled: true, ..Default::default() },
            encryption: EncryptionSettings { enabled: false, ..Default::default() },
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// Set custom cron schedule
    pub fn with_cron_schedule(self, cron_expr: String) -> BackupJob {
        let schedule = Schedule {
            frequency: ScheduleFrequency::Cron(cron_expr),
            time_of_day: None,
            window_end: None,
        };

        BackupJob {
            id: self.id,
            name: self.name,
            source_path: self.source_path,
            destination_provider: self.destination_provider,
            destination_path: self.destination_path,
            schedule: Some(schedule),
            compression: CompressionStrategy::Gzip,
            verification: VerificationSettings { enabled: true, ..Default::default() },
            encryption: EncryptionSettings { enabled: false, ..Default::default() },
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// Enable AES-256-GCM encryption
    pub fn with_encryption(self) -> BackupJob {
        BackupJob {
            id: self.id,
            name: self.name,
            source_path: self.source_path,
            destination_provider: self.destination_provider,
            destination_path: self.destination_path,
            schedule: None,
            compression: CompressionStrategy::Gzip,
            verification: VerificationSettings { enabled: true, ..Default::default() },
            encryption: EncryptionSettings { enabled: true, ..Default::default() },
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// Build the backup job with all defaults
    pub fn build(self) -> BackupJob {
        BackupJob {
            id: self.id,
            name: self.name,
            source_path: self.source_path,
            destination_provider: self.destination_provider,
            destination_path: self.destination_path,
            schedule: None,
            compression: CompressionStrategy::None,
            verification: VerificationSettings::default(),
            encryption: EncryptionSettings::default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

/// Database row representation of backup job
#[derive(FromRow, Debug, Clone)]
pub struct BackupJobRow {
    pub id: Uuid,
    pub name: String,
    pub source_path: String,
    pub dest_provider: String,
    pub dest_path: String,
    pub schedule_type: String,
    pub compression: String,
    pub encryption_enabled: bool,
    pub last_run_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<BackupJobRow> for BackupJob {
    fn from(row: BackupJobRow) -> Self {
        let schedule = match row.schedule_type.as_str() {
            "daily" => Some(Schedule {
                frequency: ScheduleFrequency::Daily,
                time_of_day: None,
                window_end: None,
            }),
            "weekly" => Some(Schedule {
                frequency: ScheduleFrequency::Weekly,
                time_of_day: None,
                window_end: None,
            }),
            "cron" => Some(Schedule {
                frequency: ScheduleFrequency::Cron("0 0 * * *".to_string()),
                time_of_day: None,
                window_end: None,
            }),
            _ => None,
        };

        let compression = match row.compression.as_str() {
            "gzip" => CompressionStrategy::Gzip,
            "zstd" => CompressionStrategy::Zstd,
            "bzip2" => CompressionStrategy::Bzip2,
            "lz4" => CompressionStrategy::Lz4,
            _ => CompressionStrategy::None,
        };

        Self {
            id: row.id,
            name: row.name,
            source_path: row.source_path,
            destination_provider: row.dest_provider,
            destination_path: row.dest_path,
            schedule,
            compression,
            verification: VerificationSettings { enabled: true, ..Default::default() },
            encryption: EncryptionSettings {
                enabled: row.encryption_enabled,
                ..Default::default()
            },
            created_at: row.created_at,
            updated_at: row.created_at,
        }
    }
}

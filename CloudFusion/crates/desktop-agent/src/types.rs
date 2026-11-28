//! Desktop agent types for device and capability management.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Device information for registered desktops
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// Unique device identifier (matches database UUID)
    pub id: Uuid,
    /// User who owns this device
    pub user_id: Uuid,
    /// Human-readable device name
    pub device_name: String,
    /// Operating system type
    pub os_type: OsType,
    /// OS version (e.g., "Windows 10", "macOS 14")
    pub os_version: String,
    /// Agent software version
    pub agent_version: String,
    /// Device hardware ID (unique identifier)
    pub hardware_id: String,
    /// CPU architecture
    pub architecture: Architecture,
    /// Amount of available RAM in bytes
    pub ram_bytes: u64,
    /// Available storage space in bytes
    pub storage_bytes: u64,
    /// When this information was last reported
    pub last_reported_at: DateTime<Utc>,
    /// Agent capabilities (what operations can run on this device)
    pub capabilities: Vec<ExecutionCapability>,
}

impl DeviceInfo {
    /// Create new device info with current timestamp
    pub fn new(
        id: Uuid,
        user_id: Uuid,
        device_name: String,
        os_type: OsType,
        os_version: String,
        agent_version: String,
        hardware_id: String,
    ) -> Self {
        Self {
            id,
            user_id,
            device_name,
            os_type,
            os_version,
            agent_version,
            hardware_id,
            architecture: Architecture::default(), // Will be updated by discover
            ram_bytes: 0,
            storage_bytes: 0,
            last_reported_at: Utc::now(),
            capabilities: vec![],
        }
    }

    /// Update reported timestamp
    pub fn update_timestamp(&mut self) {
        self.last_reported_at = Utc::now();
    }

    /// Add a capability to this device
    pub fn add_capability(&mut self, capability: ExecutionCapability) {
        self.capabilities.push(capability);
    }

    /// Check if device supports a specific operation
    pub fn supports(&self, required_capability: &ExecutionCapability) -> bool {
        self.capabilities.iter().any(|c| c == required_capability)
    }

    /// Get total capabilities count
    pub fn capability_count(&self) -> usize {
        self.capabilities.len()
    }

    /// Format for display
    pub fn format_display(&self) -> String {
        format!(
            "{} ({} {}, agent v{})",
            self.device_name,
            self.os_type,
            self.os_version,
            self.agent_version
        )
    }
}

/// Operating system type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsType {
    Windows,
    #[serde(rename = "macOS")]
    MacOs,
    Linux,
    Unknown(String), // Custom/unrecognized OS
}

impl std::fmt::Display for OsType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OsType::Windows => write!(f, "Windows"),
            OsType::MacOs => write!(f, "macOS"),
            OsType::Linux => write!(f, "Linux"),
            OsType::Unknown(s) => write!(f, "{}", s),
        }
    }
}

/// CPU architecture types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Architecture {
    X86_64,
    ARM64,
    Other(String), // Custom architecture
}

impl std::fmt::Display for Architecture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Architecture::X86_64 => write!(f, "x86_64"),
            Architecture::ARM64 => write!(f, "arm64"),
            Architecture::Other(s) => write!(f, "{}", s),
        }
    }
}

impl Default for Architecture {
    fn default() -> Self {
        Self::X86_64
    }
}

/// Execution capability supported by desktop agent
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum ExecutionCapability {
    /// Can execute file transfer operations
    FileTransfer,
    /// Can perform local file system operations
    FileSystemAccess,
    /// Can run arbitrary shell commands
    CommandExecution,
    /// Can encrypt/decrypt files
    Cryptography,
    /// Can compress/decompress data
    Compression,
    /// Can compute checksums (SHA256, MD5)
    Checksum,
    /// Can mount virtual drives (WinFsp integration)
    VirtualDriveMount,
    /// Can run sync operations
    Synchronization,
    /// Can perform backup operations
    Backup,
    /// Custom capability type
    Custom(String),
}

impl std::fmt::Display for ExecutionCapability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionCapability::FileTransfer => write!(f, "file_transfer"),
            ExecutionCapability::FileSystemAccess => write!(f, "filesystem_access"),
            ExecutionCapability::CommandExecution => write!(f, "command_execution"),
            ExecutionCapability::Cryptography => write!(f, "cryptography"),
            ExecutionCapability::Compression => write!(f, "compression"),
            ExecutionCapability::Checksum => write!(f, "checksum"),
            ExecutionCapability::VirtualDriveMount => write!(f, "virtual_drive_mount"),
            ExecutionCapability::Synchronization => write!(f, "synchronization"),
            ExecutionCapability::Backup => write!(f, "backup"),
            ExecutionCapability::Custom(s) => write!(f, "{}", s),
        }
    }
}

impl ExecutionCapability {
    /// Get human-readable display name
    pub fn display_name(&self) -> &'static str {
        match self {
            ExecutionCapability::FileTransfer => "File Transfer",
            ExecutionCapability::FileSystemAccess => "File System Access",
            ExecutionCapability::CommandExecution => "Command Execution",
            ExecutionCapability::Cryptography => "Cryptography",
            ExecutionCapability::Compression => "Compression",
            ExecutionCapability::Checksum => "Checksum Operations",
            ExecutionCapability::VirtualDriveMount => "Virtual Drive Mounting",
            ExecutionCapability::Synchronization => "Sync Operations",
            ExecutionCapability::Backup => "Backup Operations",
            ExecutionCapability::Custom(_) => "Custom Capability",
        }
    }

    /// Check if capability is essential for basic operation
    pub fn is_essential(&self) -> bool {
        matches!(
            self,
            ExecutionCapability::FileTransfer
                | ExecutionCapability::FileSystemAccess
                | ExecutionCapability::Checksum
        )
    }
}

/// Agent status for execution tracking
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentStatus {
    /// Ready to accept and execute commands
    Ready,
    /// Currently busy processing a command
    Busy,
    /// Under maintenance or paused
    Maintenance,
    /// Temporary failure (will retry)
    TemporaryFailure(String),
    /// Permanently unavailable
    Unavailable(String),
}

impl std::fmt::Display for AgentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AgentStatus::Ready => write!(f, "ready"),
            AgentStatus::Busy => write!(f, "busy"),
            AgentStatus::Maintenance => write!(f, "maintenance"),
            AgentStatus::TemporaryFailure(e) => write!(f, "temporary_failure: {}", e),
            AgentStatus::Unavailable(e) => write!(f, "unavailable: {}", e),
        }
    }
}

impl Default for AgentStatus {
    fn default() -> Self {
        Self::Ready
    }
}

/// Execution agent configuration
#[derive(Debug, Clone)]
pub struct AgentConfig {
    /// Device ID this agent is associated with
    pub device_id: Uuid,
    /// Unique agent identifier within device
    pub agent_id: Uuid,
    /// Agent type for routing commands
    pub agent_type: String,
    /// Priority level for command queuing
    pub priority: i32,
}

impl AgentConfig {
    /// Create new agent configuration
    pub fn new(device_id: Uuid, agent_id: Uuid, agent_type: String) -> Self {
        Self {
            device_id,
            agent_id,
            agent_type,
            priority: 5, // Medium priority default
        }
    }

    /// Set high priority for this agent
    pub fn with_high_priority(mut self) -> Self {
        self.priority = 10;
        self
    }

    /// Set low priority for background tasks
    pub fn with_low_priority(mut self) -> Self {
        self.priority = 1;
        self
    }
}

/// Database row representation of device info
#[derive(FromRow, Debug, Clone)]
pub struct DeviceInfoRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub device_name: String,
    pub os_type: String,
    pub os_version: String,
    pub agent_version: String,
    pub hardware_id: String,
    pub architecture: String,
    pub ram_bytes: u64,
    pub storage_bytes: u64,
    pub last_heartbeat: DateTime<Utc>,
    pub is_online: bool,
}

impl From<DeviceInfoRow> for DeviceInfo {
    fn from(row: DeviceInfoRow) -> Self {
        let os_type = match row.os_type.as_str() {
            "windows" => OsType::Windows,
            "macos" | "darwin" => OsType::MacOs,
            "linux" => OsType::Linux,
            _ => OsType::Unknown(row.os_type),
        };

        let architecture = match row.architecture.as_str() {
            "x86_64" | "amd64" => Architecture::X86_64,
            "arm64" | "aarch64" => Architecture::ARM64,
            _ => Architecture::Other(row.architecture),
        };

        Self {
            id: row.id,
            user_id: row.user_id,
            device_name: row.device_name,
            os_type,
            os_version: row.os_version,
            agent_version: row.agent_version,
            hardware_id: row.hardware_id,
            architecture,
            ram_bytes: row.ram_bytes,
            storage_bytes: row.storage_bytes,
            last_reported_at: row.last_heartbeat,
            capabilities: vec![], // Would be loaded from separate table
        }
    }
}

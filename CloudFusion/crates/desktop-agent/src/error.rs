//! Error types for desktop agent operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DesktopAgentError {
    #[error("Device not registered: {0}")]
    DeviceNotFound(String),

    #[error("Agent connection lost: {0}")]
    ConnectionLost(String),

    #[error("Command execution failed: {0}")]
    CommandExecutionFailed(String),

    #[error("Invalid command format: {0}")]
    InvalidCommand(String),

    #[error("Timeout waiting for response: {0}")]
    Timeout(String),

    #[error("Permission denied for operation: {0}")]
    PermissionDenied(String),

    #[error("Execution agent not found: {0}")]
    AgentNotFound(String),

    #[error("Device offline: {0}")]
    DeviceOffline(String),

    #[error("Capability not supported: {0}")]
    CapabilityNotSupported(String),

    #[error("Resource limit exceeded: {0}")]
    ResourceLimitExceeded(String),

    #[error("Heartbeat timeout: last seen {0}")]
    HeartbeatTimeout(String),

    #[error("Invalid capability specification: {0}")]
    InvalidCapability(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

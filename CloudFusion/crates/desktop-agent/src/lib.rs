//! Desktop agent for CloudFusion - Device communication and execution.

pub mod error;
pub mod heartbeat;
pub mod agent;
pub mod types;

pub use error::DesktopAgentError;
pub use heartbeat::HeartbeatMonitor;
pub use agent::DesktopAgent;
pub use types::{DeviceInfo, ExecutionCapability, AgentStatus};

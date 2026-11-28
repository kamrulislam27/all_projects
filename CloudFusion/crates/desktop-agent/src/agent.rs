//! Desktop agent coordination for command execution.

use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::heartbeat::{DeviceStatus, HeartbeatMonitor};
use crate::types::{AgentConfig, AgentStatus, DeviceInfo, ExecutionCapability};

/// Desktop agent for coordinating execution on registered devices
pub struct DesktopAgent {
    heartbeat_monitor: Arc<HeartbeatMonitor>,
    agents: Mutex<Vec<AgentConfig>>,
    device_info: Mutex<std::collections::HashMap<Uuid, DeviceInfo>>,
}

impl DesktopAgent {
    /// Create new desktop agent coordinator
    pub fn new(heartbeat_monitor: Arc<HeartbeatMonitor>) -> Self {
        Self {
            heartbeat_monitor,
            agents: Mutex::new(Vec::new()),
            device_info: Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Register a new device for management
    pub async fn register_device(&self, device: DeviceInfo) -> Result<(), String> {
        // Check for duplicate hardware ID
        let mut devices = self.device_info.lock().await;

        if devices.values().any(|d| d.hardware_id == device.hardware_id) {
            return Err(format!(
                "Device with hardware ID {} already registered",
                device.hardware_id
            ));
        }

        let device_id = device.id;
        devices.insert(device_id, device);
        self.heartbeat_monitor.register_device(device_id).await;

        Ok(())
    }

    /// Get device info by ID
    pub async fn get_device(&self, device_id: Uuid) -> Option<DeviceInfo> {
        let devices = self.device_info.lock().await;
        devices.get(&device_id).cloned()
    }

    /// List all registered devices
    pub async fn list_devices(&self) -> Vec<DeviceInfo> {
        let devices = self.device_info.lock().await;
        devices.values().cloned().collect()
    }

    /// Update device capabilities
    pub async fn update_device_capabilities(
        &self,
        device_id: Uuid,
        capabilities: Vec<ExecutionCapability>,
    ) -> Result<(), String> {
        let mut devices = self.device_info.lock().await;

        match devices.get_mut(&device_id) {
            Some(device) => {
                device.capabilities = capabilities;
                device.update_timestamp();
                Ok(())
            }
            None => Err(format!("Device {} not found", device_id)),
        }
    }

    /// Register an execution agent on a device
    pub async fn register_agent(&self, config: AgentConfig) {
        let mut agents = self.agents.lock().await;
        agents.push(config);
    }

    /// Get active agents for a device
    pub async fn get_agents_for_device(&self, device_id: Uuid) -> Vec<AgentConfig> {
        let agents = self.agents.lock().await;
        agents.iter()
            .filter(|a| a.device_id == device_id)
            .cloned()
            .collect()
    }

    /// Get agent status for a specific ID
    pub async fn get_agent_status(&self, _agent_id: Uuid) -> AgentStatus {
        // Implementation would track agent execution states
        // For now, return ready for all
        AgentStatus::Ready
    }

    /// Check if any device is currently online
    pub async fn has_online_devices(&self) -> bool {
        let count = self.heartbeat_monitor.get_online_count().await;
        count > 0
    }

    /// Get devices that can handle a specific capability requirement
    pub async fn find_devices_by_capability(
        &self,
        required: &ExecutionCapability,
    ) -> Vec<Uuid> {
        let devices = self.device_info.lock().await;

        devices.values()
            .filter(|d| d.supports(required))
            .map(|d| d.id)
            .collect()
    }

    /// Get total device statistics
    pub async fn get_statistics(&self) -> AgentStats {
        let online = self.heartbeat_monitor.get_online_count().await;
        let total = self.heartbeat_monitor.get_total_count().await;
        let agents = self.agents.lock().await.len();

        AgentStats {
            total_devices: total,
            online_devices: online,
            offline_devices: total.saturating_sub(online),
            active_agents: agents,
        }
    }

    /// Get device status for monitoring display
    pub async fn get_device_statuses(&self) -> Vec<DeviceStatus> {
        let monitor = &self.heartbeat_monitor;
        let statuses = monitor.get_device_status().await;

        statuses
            .into_iter()
            .map(|status| DeviceStatus {
                device_id: status.device_id,
                last_seen: status.last_seen,
                is_online: status.is_online,
                age_seconds: status.age_seconds,
            })
            .collect()
    }

    /// Send command to a specific agent (placeholder for actual command execution)
    pub async fn send_command(&self, _agent_id: Uuid, _command: &str) -> Result<(), String> {
        // Actual implementation would use WebSocket/gRPC connection
        // This is just a placeholder showing the interface
        Ok(())
    }

    /// Broadcast message to all agents on a device
    pub async fn broadcast_to_device(&self, device_id: Uuid, _message: &str) -> Result<(), String> {
        let status = self.heartbeat_monitor.is_device_online(device_id).await;
        if !status {
            return Err(format!("Device {} is offline", device_id));
        }
        Ok(())
    }

    /// Get agent configurations summary
    pub async fn get_agent_summary(&self) -> Vec<AgentSummary> {
        let agents = self.agents.lock().await;

        agents.iter()
            .map(|a| AgentSummary {
                id: a.agent_id,
                device_id: a.device_id,
                agent_type: a.agent_type.clone(),
                priority: a.priority,
            })
            .collect()
    }
}

impl Default for DesktopAgent {
    fn default() -> Self {
        Self::new(Arc::new(HeartbeatMonitor::default()))
    }
}

/// Agent statistics summary
#[derive(Debug, Clone)]
pub struct AgentStats {
    pub total_devices: usize,
    pub online_devices: usize,
    pub offline_devices: usize,
    pub active_agents: usize,
}

impl std::fmt::Display for AgentStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Agents: {} devices ({} online, {} offline), {} active agents",
            self.total_devices,
            self.online_devices,
            self.offline_devices,
            self.active_agents
        )
    }
}

/// Enhanced device status with full device info
#[derive(Debug, Clone)]
pub struct DeviceStatusWithInfo {
    pub device: Option<DeviceInfo>,
    pub online: bool,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub age_seconds: u64,
}

/// Simplified device status without full info
#[derive(Debug, Clone)]
pub struct DeviceStatusWithoutInfo {
    pub device_id: Uuid,
    pub online: bool,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub age_seconds: u64,
}

/// Simplified agent summary for display
#[derive(Debug, Clone)]
pub struct AgentSummary {
    pub id: Uuid,
    pub device_id: Uuid,
    pub agent_type: String,
    pub priority: i32,
}

impl std::fmt::Display for AgentSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Agent {} on device {}, type: {}, priority: {}",
            self.id, self.device_id, self.agent_type, self.priority
        )
    }
}

/// Agent execution context for running commands
pub struct AgentContext {
    pub device_id: Uuid,
    pub agent_id: Uuid,
    pub timeout_seconds: u64,
    pub required_capabilities: Vec<ExecutionCapability>,
}

impl AgentContext {
    /// Create new agent context with default 30 second timeout
    pub fn new(device_id: Uuid, agent_id: Uuid) -> Self {
        Self {
            device_id,
            agent_id,
            timeout_seconds: 30,
            required_capabilities: Vec::new(),
        }
    }

    /// Set execution timeout
    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = seconds;
        self
    }

    /// Specify required capabilities for this execution
    pub fn with_capability(mut self, capability: ExecutionCapability) -> Self {
        self.required_capabilities.push(capability);
        self
    }
}

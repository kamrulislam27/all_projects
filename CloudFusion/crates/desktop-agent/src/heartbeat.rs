//! Heartbeat monitoring for desktop devices.

use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::warn;
use uuid::Uuid;

/// Monitor heartbeat status of all registered devices
pub struct HeartbeatMonitor {
    /// Device last seen timestamps
    last_seen: Mutex<HashMap<Uuid, DateTime<Utc>>>,
    /// Expected interval between heartbeats (ms)
    #[allow(dead_code)]
    expected_interval_ms: u64,
    /// Timeout threshold before marking device offline (ms)
    timeout_threshold_ms: u64,
}

impl HeartbeatMonitor {
    /// Create new heartbeat monitor
    pub fn new(
        expected_interval_ms: u64,
        timeout_threshold_ms: u64,
    ) -> Self {
        Self {
            last_seen: Mutex::new(HashMap::new()),
            expected_interval_ms,
            timeout_threshold_ms,
        }
    }

    /// Register a new device for monitoring
    pub async fn register_device(&self, device_id: Uuid) {
        let mut last_seen = self.last_seen.lock().await;
        *last_seen.entry(device_id).or_insert(Utc::now()) = Utc::now();
    }

    /// Update heartbeat timestamp for a device
    pub async fn record_heartbeat(&self, device_id: Uuid) {
        let mut last_seen = self.last_seen.lock().await;
        *last_seen.entry(device_id).or_insert(Utc::now()) = Utc::now();
    }

    /// Check if device is considered online based on heartbeat age
    pub async fn is_device_online(&self, device_id: Uuid) -> bool {
        let last_seen = self.last_seen.lock().await;
        let now = Utc::now();

        match last_seen.get(&device_id) {
            Some(timestamp) => {
                let age_ms = now.signed_duration_since(*timestamp).num_milliseconds() as u64;
                age_ms < self.timeout_threshold_ms
            }
            None => false,
        }
    }

    /// Get all devices and their online status
    pub async fn get_device_status(&self) -> Vec<DeviceStatus> {
        let last_seen = self.last_seen.lock().await;
        let now = Utc::now();

        last_seen.iter()
            .map(|(&device_id, timestamp)| {
                let age_ms = now.signed_duration_since(*timestamp).num_milliseconds() as u64;
                DeviceStatus {
                    device_id,
                    last_seen: *timestamp,
                    is_online: age_ms < self.timeout_threshold_ms,
                    age_seconds: age_ms / 1000,
                }
            })
            .collect()
    }

    /// Get count of currently online devices
    pub async fn get_online_count(&self) -> usize {
        let last_seen = self.last_seen.lock().await;
        let now = Utc::now();

        last_seen.iter()
            .filter(|(_, timestamp)| {
                let age_ms = now.signed_duration_since(*timestamp).num_milliseconds() as u64;
                age_ms < self.timeout_threshold_ms
            })
            .count()
    }

    /// Get count of all tracked devices
    pub async fn get_total_count(&self) -> usize {
        self.last_seen.lock().await.len()
    }

    /// Find devices that haven't sent heartbeat in timeout period
    pub async fn find_timeout_devices(&self) -> Vec<Uuid> {
        let last_seen = self.last_seen.lock().await;
        let now = Utc::now();

        last_seen.iter()
            .filter_map(|(device_id, timestamp)| {
                let age_ms = now.signed_duration_since(*timestamp).num_milliseconds() as u64;
                if age_ms >= self.timeout_threshold_ms {
                    Some(*device_id)
                } else {
                    None
                }
            })
            .collect()
    }

    /// Clean up stale device entries (older than 30 days)
    pub async fn cleanup_stale(&self, max_age_days: i64) -> u32 {
        let mut last_seen = self.last_seen.lock().await;
        let now = Utc::now();
        let cutoff = now - chrono::Duration::days(max_age_days);

        let stale: Vec<Uuid> = last_seen.iter()
            .filter(|(_, &ts)| ts < cutoff)
            .map(|(&id, _)| id)
            .collect();

        for id in &stale {
            last_seen.remove(id);
        }

        stale.len() as u32
    }

    /// Get age of device's last heartbeat
    pub async fn get_device_age_seconds(&self, device_id: Uuid) -> Option<u64> {
        let last_seen = self.last_seen.lock().await;

        last_seen.get(&device_id)
            .map(|timestamp| {
                let now = Utc::now();
                now.signed_duration_since(*timestamp).num_seconds() as u64
            })
    }
}

/// Status of a monitored device
#[derive(Debug, Clone)]
pub struct DeviceStatus {
    pub device_id: Uuid,
    pub last_seen: DateTime<Utc>,
    pub is_online: bool,
    /// Age in seconds since last heartbeat
    pub age_seconds: u64,
}

impl std::fmt::Display for DeviceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Device {} (online: {}, last seen {}s ago)",
            self.device_id,
            if self.is_online { "yes" } else { "no" },
            self.age_seconds
        )
    }
}

impl Default for HeartbeatMonitor {
    fn default() -> Self {
        Self::new(10000, 60000) // 10s expected, 60s timeout
    }
}

/// Background task to continuously monitor device health
pub struct DeviceHealthMonitor {
    heartbeat_monitor: Arc<HeartbeatMonitor>,
    notification_callback: Option<Box<dyn Fn(Uuid) + Send + Sync>>,
}

impl DeviceHealthMonitor {
    /// Create new device health monitor with optional callback for offline devices
    pub fn new(
        heartbeat_monitor: Arc<HeartbeatMonitor>,
        notification_callback: Option<Box<dyn Fn(Uuid) + Send + Sync>>,
    ) -> Self {
        Self {
            heartbeat_monitor,
            notification_callback,
        }
    }

    /// Start monitoring loop - checks for offline devices every minute
    pub fn start(self) -> tokio::task::JoinHandle<()> {
        let monitor = Arc::new(self);
        let interval = std::time::Duration::from_secs(60);

        tokio::spawn(async move {
            loop {
                monitor.check_offline_devices().await;
                tokio::time::sleep(interval).await;
            }
        })
    }

    /// Check for devices that have timed out and notify callback if set
    async fn check_offline_devices(&self) {
        let offline = self.heartbeat_monitor.find_timeout_devices().await;

        for device_id in offline {
            warn!("Device {} has timed out", device_id);

            if let Some(callback) = &self.notification_callback {
                callback(device_id);
            }
        }
    }
}

/// Monitor state for serialization/diagnostics
#[derive(Debug, Clone)]
pub struct MonitorStats {
    pub total_tracked: usize,
    pub online_count: usize,
    pub offline_count: usize,
}

//! Notification delivery channels and dispatch.

use serde::{Deserialize, Serialize};

use crate::message::{NotificationMessage, PriorityLevel};

/// Supported delivery channels for notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NotificationChannel {
    /// In-app notification center
    InApp,
    /// Email delivery
    Email,
    /// Push notification to registered devices
    Push,
    /// WebSocket real-time delivery
    WebSocket,
}

impl std::fmt::Display for NotificationChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotificationChannel::InApp => write!(f, "in_app"),
            NotificationChannel::Email => write!(f, "email"),
            NotificationChannel::Push => write!(f, "push"),
            NotificationChannel::WebSocket => write!(f, "websocket"),
        }
    }
}

/// Status of a notification delivery attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveryStatus {
    /// Waiting in queue
    Pending,
    /// Currently being delivered
    Sending,
    /// Delivered successfully
    Delivered,
    /// Delivery failed after retries
    Failed,
    /// Cancelled before delivery
    Cancelled,
}

/// A delivery record tracking one notification's journey to a channel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationDelivery {
    /// Notification being delivered
    pub message: NotificationMessage,
    /// Target delivery channel
    pub channel: NotificationChannel,
    /// Current delivery status
    pub status: DeliveryStatus,
    /// Number of delivery attempts made
    pub attempts: u32,
    /// Last error message if delivery failed
    pub last_error: Option<String>,
}

impl NotificationDelivery {
    /// Create a new pending delivery for a channel.
    pub fn new(message: NotificationMessage, channel: NotificationChannel) -> Self {
        Self {
            message,
            channel,
            status: DeliveryStatus::Pending,
            attempts: 0,
            last_error: None,
        }
    }

    /// Whether this delivery should be retried after a failure.
    pub fn should_retry(&self, max_attempts: u32) -> bool {
        self.status == DeliveryStatus::Failed && self.attempts < max_attempts
    }

    /// Priority-based channel ordering hint (higher = more urgent).
    pub fn urgency_rank(&self) -> u8 {
        match self.message.priority {
            PriorityLevel::Urgent => 4,
            PriorityLevel::High => 3,
            PriorityLevel::Normal => 2,
            PriorityLevel::Low => 1,
        }
    }
}

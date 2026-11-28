//! Notification type definitions shared across the module.

pub use crate::message::{NotificationType, PriorityLevel};

/// Lifecycle status of a stored notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationStatus {
    /// Created but not yet delivered
    Pending,
    /// Sent to delivery channel(s)
    Sent,
    /// User has read the notification
    Read,
    /// Delivery failed permanently
    Failed,
    /// Expired past retention window
    Expired,
}

use serde::{Deserialize, Serialize};

/// Which channels a given notification type supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChannelCapability {
    /// In-app only
    InAppOnly,
    /// In-app and email
    InAppEmail,
    /// All channels supported
    AllChannels,
}

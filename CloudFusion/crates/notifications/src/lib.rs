//! Notifications module for CloudFusion - Multi-channel notification delivery.

pub mod error;
pub mod message;
pub mod delivery;
pub mod preferences;
pub mod types;

pub use error::NotificationError;
pub use message::NotificationMessage;
pub use delivery::{NotificationChannel, NotificationDelivery};
pub use preferences::UserPreferences;
pub use types::{NotificationType, PriorityLevel, NotificationStatus, ChannelCapability};

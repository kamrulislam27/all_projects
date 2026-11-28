//! Error types for notification operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum NotificationError {
    #[error("Notification not found: {0}")]
    NotFound(String),

    #[error("Failed to send notification via channel: {channel}")]
    DeliveryFailed { channel: String },

    #[error("Invalid recipient: {0}")]
    InvalidRecipient(String),

    #[error("User has disabled notifications of this type: {0}")]
    TypeDisabled(String),

    #[error("Notification rate limited for user")]
    RateLimited,

    #[error("Template not found: {0}")]
    TemplateNotFound(String),

    #[error("Invalid notification format: {0}")]
    InvalidFormat(String),

    #[error("Channel temporarily unavailable: {channel}")]
    ChannelUnavailable { channel: String },

    #[error("Failed to parse notification data: {0}")]
    ParseError(String),

    #[error("Queue is full, cannot enqueue notification")]
    QueueFull,

    #[error("Delivery already attempted: {0}")]
    AlreadyAttempted(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for NotificationError {
    fn from(err: sqlx::Error) -> Self {
        NotificationError::Internal(format!("Database error: {}", err))
    }
}

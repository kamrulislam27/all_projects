//! User notification preferences.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::message::NotificationType;

/// Per-user notification preference settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    /// User these preferences belong to
    pub user_id: Uuid,
    /// Master switch: false disables all notifications
    pub enabled: bool,
    /// Notification types the user has opted out of
    pub disabled_types: Vec<String>,
    /// Whether email delivery is allowed for this user
    pub email_enabled: bool,
    /// Whether push delivery is allowed for this user
    pub push_enabled: bool,
    /// Quiet hours start (0-23 UTC), no non-urgent delivery outside range
    pub quiet_hours_start: Option<u8>,
    /// Quiet hours end (0-23 UTC)
    pub quiet_hours_end: Option<u8>,
}

impl UserPreferences {
    /// Create default preferences: everything enabled.
    pub fn default_for(user_id: Uuid) -> Self {
        Self {
            user_id,
            enabled: true,
            disabled_types: Vec::new(),
            email_enabled: true,
            push_enabled: true,
            quiet_hours_start: None,
            quiet_hours_end: None,
        }
    }

    /// Check whether a notification type should be delivered to this user.
    pub fn allows(&self, notification_type: &NotificationType) -> bool {
        if !self.enabled {
            return false;
        }
        let type_key = notification_type.to_string();
        !self.disabled_types.contains(&type_key)
    }

    /// Disable a specific notification type.
    pub fn disable_type(&mut self, notification_type: &NotificationType) {
        let type_key = notification_type.to_string();
        if !self.disabled_types.contains(&type_key) {
            self.disabled_types.push(type_key);
        }
    }

    /// Enable a specific notification type.
    pub fn enable_type(&mut self, notification_type: &NotificationType) {
        let type_key = notification_type.to_string();
        self.disabled_types.retain(|t| *t != type_key);
    }
}

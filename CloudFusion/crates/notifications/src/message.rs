//! Notification message construction and formatting.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Notification type classification
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationType {
    /// System-generated notifications (updates, maintenance)
    System,
    /// Security alerts (login attempts, password changes)
    Security,
    /// File operation notifications (transfer complete, sync done)
    FileOperation,
    /// Backup completion or failure notifications
    Backup,
    /// Storage usage warnings
    StorageWarning,
    /// Subscription/payment reminders
    Billing,
    /// Feature announcements and updates
    Announcement,
    /// User-triggered notifications (mentions, shares)
    Social,
    /// Custom application-specific notifications
    Custom(String),
}

impl std::fmt::Display for NotificationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotificationType::System => write!(f, "system"),
            NotificationType::Security => write!(f, "security"),
            NotificationType::FileOperation => write!(f, "file_operation"),
            NotificationType::Backup => write!(f, "backup"),
            NotificationType::StorageWarning => write!(f, "storage_warning"),
            NotificationType::Billing => write!(f, "billing"),
            NotificationType::Announcement => write!(f, "announcement"),
            NotificationType::Social => write!(f, "social"),
            NotificationType::Custom(t) => write!(f, "{}", t),
        }
    }
}

/// Priority level for notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PriorityLevel {
    /// Lowest priority - can be batched
    Low,
    /// Normal priority - standard delivery
    Normal,
    /// High priority - immediate delivery
    High,
    /// Urgent - always interrupt user
    Urgent,
}

impl std::fmt::Display for PriorityLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PriorityLevel::Low => write!(f, "low"),
            PriorityLevel::Normal => write!(f, "normal"),
            PriorityLevel::High => write!(f, "high"),
            PriorityLevel::Urgent => write!(f, "urgent"),
        }
    }
}

/// Complete notification message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationMessage {
    /// Unique notification identifier
    pub id: Uuid,
    /// Recipient user ID
    pub recipient_id: Uuid,
    /// Notification type classification
    pub notification_type: NotificationType,
    /// Priority level
    pub priority: PriorityLevel,
    /// Short title displayed to user
    pub title: String,
    /// Detailed message body
    pub message: String,
    /// Action URL for deep linking (optional)
    pub action_url: Option<String>,
    /// Custom metadata/extra data
    pub metadata: std::collections::HashMap<String, serde_json::Value>,
    /// When notification was created
    pub created_at: DateTime<Utc>,
    /// Scheduled send time (None = send immediately)
    pub scheduled_at: Option<DateTime<Utc>>,
}

impl NotificationMessage {
    /// Create a new notification message
    pub fn new(
        id: Uuid,
        recipient_id: Uuid,
        notification_type: NotificationType,
        title: String,
        message: String,
    ) -> Self {
        Self {
            id,
            recipient_id,
            notification_type,
            priority: PriorityLevel::Normal,
            title,
            message,
            action_url: None,
            metadata: std::collections::HashMap::new(),
            created_at: Utc::now(),
            scheduled_at: None,
        }
    }

    /// Create with urgent priority for critical alerts
    pub fn urgent(id: Uuid, recipient_id: Uuid, title: String, message: String) -> Self {
        Self {
            id,
            recipient_id,
            notification_type: NotificationType::System,
            priority: PriorityLevel::Urgent,
            title,
            message,
            action_url: None,
            metadata: std::collections::HashMap::new(),
            created_at: Utc::now(),
            scheduled_at: None,
        }
    }

    /// Set notification priority
    pub fn with_priority(mut self, priority: PriorityLevel) -> Self {
        self.priority = priority;
        self
    }

    /// Set action URL for deep linking
    pub fn with_action(mut self, url: String) -> Self {
        self.action_url = Some(url);
        self
    }

    /// Add custom metadata field
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Schedule notification for future delivery
    pub fn with_scheduled_send(mut self, send_at: DateTime<Utc>) -> Self {
        self.scheduled_at = Some(send_at);
        self
    }

    /// Check if notification should be sent immediately
    pub fn is_immediate(&self) -> bool {
        self.scheduled_at.is_none() || self.scheduled_at.unwrap() <= Utc::now()
    }

    /// Format message for display with title separator
    pub fn formatted_message(&self) -> String {
        format!("{}: {}", self.title, self.message)
    }

    /// Get notification subject for email subjects
    pub fn subject(&self) -> String {
        match self.priority {
            PriorityLevel::Urgent => format!("[URGENT] {}", self.title),
            PriorityLevel::High => format!("[Important] {}", self.title),
            _ => self.title.clone(),
        }
    }

    /// Get short identifier for notifications list
    pub fn display_title(&self) -> String {
        match &self.notification_type {
            NotificationType::System => "System".to_string(),
            NotificationType::Security => "Security Alert".to_string(),
            NotificationType::FileOperation => "File Operation".to_string(),
            NotificationType::Backup => "Backup Status".to_string(),
            NotificationType::StorageWarning => "Storage Alert".to_string(),
            NotificationType::Billing => "Payment".to_string(),
            NotificationType::Announcement => "Announcement".to_string(),
            NotificationType::Social => "Activity".to_string(),
            NotificationType::Custom(t) => t.clone(),
        }
    }

    /// Get human-readable priority label
    pub fn priority_label(&self) -> &'static str {
        match self.priority {
            PriorityLevel::Low => "Low",
            PriorityLevel::Normal => "Normal",
            PriorityLevel::High => "High",
            PriorityLevel::Urgent => "URGENT",
        }
    }
}

/// Notification template for generating messages dynamically
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationTemplate {
    /// Unique template identifier
    pub id: String,
    /// Template name
    pub name: String,
    /// Default subject/title
    pub default_subject: String,
    /// Body template with {{variable}} placeholders
    pub body_template: String,
    /// Default notification type
    pub default_type: NotificationType,
    /// Default priority level
    pub default_priority: PriorityLevel,
    /// Variables required by this template
    pub required_variables: Vec<String>,
}

impl NotificationTemplate {
    /// Create new notification template
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            default_subject: String::new(),
            body_template: String::new(),
            default_type: NotificationType::System,
            default_priority: PriorityLevel::Normal,
            required_variables: vec![],
        }
    }

    /// Set template variables (e.g., username, workspace name)
    pub fn with_variables(mut self, variables: Vec<String>) -> Self {
        self.required_variables = variables;
        self
    }

    /// Render template with provided values
    pub fn render(&self, vars: &std::collections::HashMap<String, String>) -> Option<NotificationMessage> {
        // Validate all required variables are present
        for var in &self.required_variables {
            if !vars.contains_key(var) {
                return None;
            }
        }

        let mut subject = self.default_subject.clone();
        let mut body = self.body_template.clone();

        // Simple variable substitution (in production use proper templating engine)
        for (key, value) in vars {
            let placeholder = format!("{{{}}}", key);
            if subject.contains(&placeholder) {
                subject = subject.replace(&placeholder, value);
            }
            if body.contains(&placeholder) {
                body = body.replace(&placeholder, value);
            }
        }

        Some(NotificationMessage::new(
            Uuid::new_v4(),
            Uuid::nil(), // recipient would be set separately
            self.default_type.clone(),
            subject,
            body,
        ))
    }
}

/// Batch notification for multi-user broadcasts
#[derive(Debug, Clone)]
pub struct NotificationBatch {
    pub batch_id: Uuid,
    pub title: String,
    pub message: String,
    pub recipient_count: usize,
    pub scheduled_for: Option<DateTime<Utc>>,
}

impl NotificationBatch {
    /// Create new batch notification
    pub fn new(batch_id: Uuid, title: String, message: String) -> Self {
        Self {
            batch_id,
            title,
            message,
            recipient_count: 0,
            scheduled_for: None,
        }
    }

    /// Add recipient count (for tracking)
    pub fn with_recipients(mut self, count: usize) -> Self {
        self.recipient_count = count;
        self
    }

    /// Schedule batch for later delivery
    pub fn scheduled_at(mut self, time: DateTime<Utc>) -> Self {
        self.scheduled_for = Some(time);
        self
    }

    /// Format for admin dashboard display
    pub fn summary(&self) -> String {
        format!(
            "Batch {} to {}: \"{}\"",
            self.batch_id,
            self.recipient_count,
            self.title
        )
    }
}

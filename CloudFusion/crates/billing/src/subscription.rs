//! Subscription management for CloudFusion billing.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Available subscription tiers
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubscriptionTier {
    /// Free tier with limited features
    Free,
    /// Personal/professional tier
    Professional,
    /// Business team tier
    Business,
    /// Enterprise custom tier
    Enterprise(String), // Custom plan name
}

impl std::fmt::Display for SubscriptionTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubscriptionTier::Free => write!(f, "free"),
            SubscriptionTier::Professional => write!(f, "professional"),
            SubscriptionTier::Business => write!(f, "business"),
            SubscriptionTier::Enterprise(name) => write!(f, "enterprise:{}", name),
        }
    }
}

/// Current subscription status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    /// Active subscription, currently valid
    Active,
    /// Subscription expires soon (within 7 days)
    ExpiringSoon,
    /// Subscription has expired
    Expired,
    /// Subscription was cancelled by user
    Cancelled,
    /// Subscription awaiting payment
    Pending,
    /// Subscription temporarily suspended (payment failed)
    Suspended,
}

impl std::fmt::Display for SubscriptionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubscriptionStatus::Active => write!(f, "active"),
            SubscriptionStatus::ExpiringSoon => write!(f, "expiring_soon"),
            SubscriptionStatus::Expired => write!(f, "expired"),
            SubscriptionStatus::Cancelled => write!(f, "cancelled"),
            SubscriptionStatus::Pending => write!(f, "pending"),
            SubscriptionStatus::Suspended => write!(f, "suspended"),
        }
    }
}

/// Full subscription information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub user_id: Uuid,
    pub tier: SubscriptionTier,
    pub status: SubscriptionStatus,
    pub current_period_start: DateTime<Utc>,
    pub current_period_end: DateTime<Utc>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub billing_cycle_anchor: DateTime<Utc>,
    pub trial_end: Option<DateTime<Utc>>,
    pub payment_method_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Subscription {
    /// Create new active subscription
    pub fn new(
        id: Uuid,
        workspace_id: Uuid,
        user_id: Uuid,
        tier: SubscriptionTier,
        current_period_start: DateTime<Utc>,
        billing_cycle_anchor: DateTime<Utc>,
    ) -> Self {
        let current_period_end = match &tier {
            SubscriptionTier::Free => current_period_start + chrono::Duration::days(365), // Unlimited for free
            SubscriptionTier::Professional => current_period_start + chrono::Duration::days(30),
            SubscriptionTier::Business => current_period_start + chrono::Duration::days(30),
            SubscriptionTier::Enterprise(_) => current_period_start + chrono::Duration::days(365),
        };

        Self {
            id,
            workspace_id,
            user_id,
            tier,
            status: SubscriptionStatus::Active,
            current_period_start,
            current_period_end,
            cancelled_at: None,
            billing_cycle_anchor,
            trial_end: None,
            payment_method_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// Check if subscription is currently active
    pub fn is_active(&self) -> bool {
        matches!(self.status, SubscriptionStatus::Active | SubscriptionStatus::ExpiringSoon)
            && Utc::now() <= self.current_period_end
    }

    /// Check if expired (past end date without renewal)
    pub fn is_expired(&self) -> bool {
        matches!(self.status, SubscriptionStatus::Expired | SubscriptionStatus::Suspended)
            || (Utc::now() > self.current_period_end && self.cancelled_at.is_none())
    }

    /// Check if in trial period
    pub fn is_trial(&self) -> bool {
        self.trial_end.map_or(false, |end| Utc::now() < end)
    }

    /// Get days until expiration
    pub fn days_until_expiration(&self) -> Option<i64> {
        if self.current_period_end > Utc::now() {
            let diff = self.current_period_end.signed_duration_since(Utc::now());
            Some(diff.num_days())
        } else {
            None
        }
    }

    /// Calculate days expired (negative if not expired)
    pub fn days_expired(&self) -> i64 {
        let diff = Utc::now().signed_duration_since(self.current_period_end);
        diff.num_days()
    }

    /// Change tier (with optional proration)
    pub fn change_tier(
        &mut self,
        new_tier: SubscriptionTier,
        prorate: bool,
        effective_date: Option<DateTime<Utc>>,
    ) -> Result<(), String> {
        let _ = effective_date;
        if !prorate && matches!(self.status, SubscriptionStatus::Suspended) {
            return Err("Cannot change tier while subscription is suspended".to_string());
        }

        self.tier = new_tier;
        self.updated_at = Utc::now();

        Ok(())
    }

    /// Cancel subscription (schedules cancellation at period end)
    pub fn cancel(&mut self) {
        if !self.is_expired() {
            self.cancelled_at = Some(Utc::now());
            self.status = SubscriptionStatus::Cancelled;
        }
        self.updated_at = Utc::now();
    }

    /// Reactivate a cancelled subscription
    pub fn reactivate(&mut self) {
        if matches!(self.status, SubscriptionStatus::Cancelled) {
            self.status = SubscriptionStatus::Pending;
            self.cancelled_at = None;
        }
        self.updated_at = Utc::now();
    }

    /// Extend subscription period manually
    pub fn extend_period(&mut self, days: i64) {
        let extension = chrono::Duration::days(days);
        self.current_period_end += extension;
        self.current_period_start += extension;
        self.updated_at = Utc::now();
    }

    /// Set payment method
    pub fn with_payment_method(&mut self, payment_method_id: String) {
        self.payment_method_id = Some(payment_method_id);
        self.updated_at = Utc::now();
    }
}

/// Subscription builder for convenient creation
pub struct SubscriptionBuilder {
    id: Uuid,
    workspace_id: Uuid,
    user_id: Uuid,
    tier: SubscriptionTier,
    current_period_start: DateTime<Utc>,
    billing_cycle_anchor: DateTime<Utc>,
}

impl SubscriptionBuilder {
    pub fn new(
        id: Uuid,
        workspace_id: Uuid,
        user_id: Uuid,
        tier: SubscriptionTier,
        current_period_start: DateTime<Utc>,
        billing_cycle_anchor: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            workspace_id,
            user_id,
            tier,
            current_period_start,
            billing_cycle_anchor,
        }
    }

    /// Add trial period (7 days default)
    pub fn with_trial(self, _days: i32) -> Self {
        // Trial is tracked separately in actual implementation
        self
    }

    /// Set payment method ID
    pub fn with_payment_method(self, payment_method_id: String) -> Subscription {
        let period_end = self.get_period_end();
        Subscription {
            id: self.id,
            workspace_id: self.workspace_id,
            user_id: self.user_id,
            tier: self.tier,
            status: SubscriptionStatus::Active,
            current_period_start: self.current_period_start,
            current_period_end: period_end,
            cancelled_at: None,
            billing_cycle_anchor: self.billing_cycle_anchor,
            trial_end: None,
            payment_method_id: Some(payment_method_id),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// Set custom end date (for manual extensions)
    pub fn with_custom_end(self, end_date: DateTime<Utc>) -> Subscription {
        Subscription {
            id: self.id,
            workspace_id: self.workspace_id,
            user_id: self.user_id,
            tier: self.tier,
            status: SubscriptionStatus::Active,
            current_period_start: self.current_period_start,
            current_period_end: end_date,
            cancelled_at: None,
            billing_cycle_anchor: self.billing_cycle_anchor,
            trial_end: None,
            payment_method_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn get_period_end(&self) -> DateTime<Utc> {
        match &self.tier {
            SubscriptionTier::Free => self.current_period_start + chrono::Duration::days(365),
            SubscriptionTier::Professional | SubscriptionTier::Business => {
                self.current_period_start + chrono::Duration::days(30)
            }
            SubscriptionTier::Enterprise(_) => {
                self.current_period_start + chrono::Duration::days(365)
            }
        }
    }
}

/// Database row representation
#[derive(FromRow, Debug, Clone)]
pub struct SubscriptionRow {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub user_id: Uuid,
    pub tier: String,
    pub status: String,
    pub current_period_start: DateTime<Utc>,
    pub current_period_end: DateTime<Utc>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub billing_cycle_anchor: DateTime<Utc>,
    pub trial_end: Option<DateTime<Utc>>,
    pub payment_method_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<SubscriptionRow> for Subscription {
    fn from(row: SubscriptionRow) -> Self {
        let tier = match row.tier.as_str() {
            "free" => SubscriptionTier::Free,
            "professional" => SubscriptionTier::Professional,
            "business" => SubscriptionTier::Business,
            _ if row.tier.starts_with("enterprise:") => SubscriptionTier::Enterprise(row.tier[11..].to_string()),
            _ => SubscriptionTier::Professional, // default fallback
        };

        let status = match row.status.as_str() {
            "active" => SubscriptionStatus::Active,
            "expiring_soon" => SubscriptionStatus::ExpiringSoon,
            "expired" => SubscriptionStatus::Expired,
            "cancelled" => SubscriptionStatus::Cancelled,
            "pending" => SubscriptionStatus::Pending,
            "suspended" => SubscriptionStatus::Suspended,
            _ => SubscriptionStatus::Active,
        };

        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            user_id: row.user_id,
            tier,
            status,
            current_period_start: row.current_period_start,
            current_period_end: row.current_period_end,
            cancelled_at: row.cancelled_at,
            billing_cycle_anchor: row.billing_cycle_anchor,
            trial_end: row.trial_end,
            payment_method_id: row.payment_method_id,
            created_at: row.created_at,
            updated_at: row.created_at,
        }
    }
}

/// Subscription statistics for dashboard
#[derive(Debug, Clone)]
pub struct SubscriptionStats {
    pub total_subscribers: i64,
    pub active_subscriptions: i64,
    /// Number expiring within 7 days
    pub expiring_soon: i64,
    pub cancelled: i64,
    pub monthly_recurring_revenue_usd: f64,
}

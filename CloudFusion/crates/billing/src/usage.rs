//! Usage tracking and quota management.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Usage metric types for billing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub enum UsageMetric {
    /// Storage used (in bytes)
    StorageBytes,
    /// Files transferred (count)
    Transfers,
    /// API calls made
    ApiCalls,
    /// Active users in workspace
    ActiveUsers,
    /// Backups created
    Backups,
    /// Sync operations performed
    SyncOperations,
}

impl std::fmt::Display for UsageMetric {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UsageMetric::StorageBytes => write!(f, "storage_bytes"),
            UsageMetric::Transfers => write!(f, "transfers"),
            UsageMetric::ApiCalls => write!(f, "api_calls"),
            UsageMetric::ActiveUsers => write!(f, "active_users"),
            UsageMetric::Backups => write!(f, "backups"),
            UsageMetric::SyncOperations => write!(f, "sync_operations"),
        }
    }
}

/// Record of usage for a workspace/period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub user_id: Option<Uuid>,
    pub metric: UsageMetric,
    pub value: u64, // Cumulative or instantaneous value
    period_start: DateTime<Utc>,
    period_end: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl UsageRecord {
    /// Create new usage record
    pub fn new(
        id: Uuid,
        workspace_id: Uuid,
        metric: UsageMetric,
        value: u64,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            workspace_id,
            user_id: None,
            metric,
            value,
            period_start,
            period_end,
            created_at: Utc::now(),
        }
    }

    /// Get usage as percentage of quota (if known)
    pub fn percentage_of(&self, quota_value: u64) -> f32 {
        if quota_value == 0 {
            0.0
        } else {
            (self.value as f32 / quota_value as f32) * 100.0
        }
    }

    /// Check if over quota
    pub fn is_over_quota(&self, quota_value: u64) -> bool {
        self.value >= quota_value
    }

    /// Remaining usage before hitting quota
    pub fn remaining_to_quota(&self, quota_value: u64) -> u64 {
        quota_value.saturating_sub(self.value)
    }
}

/// Usage quota configuration for a plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageQuota {
    /// Metric this quota applies to
    pub metric: UsageMetric,
    /// Limit value (0 = unlimited)
    pub limit: u64,
    /// Reset period for the quota (days)
    pub reset_period_days: i32,
}

impl UsageQuota {
    /// Check if usage is within quota
    pub fn is_within(&self, current_usage: u64) -> bool {
        self.limit == 0 || current_usage < self.limit
    }

    /// Get remaining usage before limit
    pub fn remaining(&self, current_usage: u64) -> u64 {
        if self.limit == 0 {
            u64::MAX // Unlimited
        } else {
            self.limit.saturating_sub(current_usage)
        }
    }

    /// Get usage percentage
    pub fn usage_percentage(&self, current_usage: u64) -> f32 {
        if self.limit == 0 {
            0.0 // Unlimited - no percentage tracking needed
        } else {
            (current_usage as f32 / self.limit as f32) * 100.0
        }
    }
}

/// Usage tracker for monitoring consumption
pub struct UsageTracker {
    /// Current usage values by workspace and metric
    current_usage: std::sync::Mutex<
        std::collections::HashMap<(Uuid, UsageMetric), u64>
    >,
    /// Quota settings by workspace
    quotas: std::sync::Mutex<
        std::collections::HashMap<Uuid, Vec<UsageQuota>>
    >,
}

impl UsageTracker {
    /// Create new usage tracker
    pub fn new() -> Self {
        Self {
            current_usage: std::sync::Mutex::new(std::collections::HashMap::new()),
            quotas: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Record a usage increment for a workspace/metric
    pub fn record(&self, workspace_id: Uuid, metric: UsageMetric, value: u64) {
        let mut usage = self.current_usage.lock().unwrap();
        let key = (workspace_id, metric);
        *usage.entry(key).or_insert(0) += value;
    }

    /// Get current usage for workspace/metric
    pub fn get_usage(&self, workspace_id: Uuid, metric: UsageMetric) -> u64 {
        let usage = self.current_usage.lock().unwrap();
        *usage.get(&(workspace_id, metric)).unwrap_or(&0)
    }

    /// Set quotas for a workspace
    pub fn set_quotas(
        &self,
        workspace_id: Uuid,
        quotas: Vec<UsageQuota>,
    ) {
        let mut ws_quotas = self.quotas.lock().unwrap();
        ws_quotas.insert(workspace_id, quotas);
    }

    /// Get quotas for a workspace
    pub fn get_quotas(&self, workspace_id: Uuid) -> Vec<UsageQuota> {
        let quotas = self.quotas.lock().unwrap();
        quotas.get(&workspace_id).cloned().unwrap_or_default()
    }

    /// Check if workspace is over any quota
    pub fn check_quotas(&self, workspace_id: Uuid) -> Vec<QuotaStatus> {
        let usage = self.current_usage.lock().unwrap();
        let quotas = self.quotas.lock().unwrap();

        let ws_quotas = quotas.get(&workspace_id).cloned().unwrap_or_default();
        let mut statuses = Vec::new();

        for quota in &ws_quotas {
            let current = *usage.get(&(workspace_id, quota.metric)).unwrap_or(&0);

            statuses.push(QuotaStatus {
                metric: quota.metric,
                limit: quota.limit,
                current_usage: current,
                remaining: quota.remaining(current),
                usage_percentage: quota.usage_percentage(current),
                is_within: quota.is_within(current),
            });
        }

        // Add entries for metrics without explicit quotas (track anyway)
        let tracked_metrics = usage.keys().map(|(_, metric)| *metric).collect::<Vec<_>>();
        for metric in tracked_metrics {
            if ws_quotas.iter().all(|q| q.metric != metric) {
                let current = *usage.get(&(workspace_id, metric)).unwrap_or(&0);
                statuses.push(QuotaStatus {
                    metric,
                    limit: u64::MAX, // Unlimited tracking
                    current_usage: current,
                    remaining: u64::MAX - current,
                    usage_percentage: 0.0,
                    is_within: true,
                });
            }
        }

        statuses.sort_by_key(|s| s.metric);
        statuses
    }

    /// Reset usage counters for a workspace (new billing period)
    pub fn reset_for_period(&self, workspace_id: Uuid) {
        let mut usage = self.current_usage.lock().unwrap();

        // Remove all entries for this workspace
        usage.retain(|(wid, _), _| *wid != workspace_id);
    }

    /// Get usage summary for a workspace
    pub fn get_summary(&self, workspace_id: Uuid) -> UsageSummary {
        let usage = self.current_usage.lock().unwrap();
        let quotas = self.quotas.lock().unwrap();

        let mut total_value = 0u64;
        let mut metric_count = 0usize;
        let mut over_quota_count = 0usize;

        for ((wid, _metric), value) in usage.iter() {
            if *wid == workspace_id {
                total_value += value;
                metric_count += 1;

                // Check if over quota
                if let Some(ws_quotas) = quotas.get(wid) {
                    for quota in ws_quotas {
                        if quota.metric == *_metric && !quota.is_within(*value) {
                            over_quota_count += 1;
                            break;
                        }
                    }
                }
            }
        }

        UsageSummary {
            workspace_id,
            total_usage_value: total_value,
            metrics_tracked: metric_count as u32,
            quotas_exceeded: over_quota_count as u32,
        }
    }
}

impl Default for UsageTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Status of a single quota check
#[derive(Debug, Clone)]
pub struct QuotaStatus {
    pub metric: UsageMetric,
    pub limit: u64,
    pub current_usage: u64,
    pub remaining: u64,
    pub usage_percentage: f32,
    pub is_within: bool,
}

impl std::fmt::Display for QuotaStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {}/{} ({:.1}%) {} quota",
            self.metric,
            self.current_usage,
            if self.limit == u64::MAX { "unlimited".to_string() }
            else { self.limit.to_string() },
            self.usage_percentage,
            if self.is_within { "within" } else { "EXCEEDING" }
        )
    }
}

/// Summary of usage for a workspace
#[derive(Debug, Clone)]
pub struct UsageSummary {
    pub workspace_id: Uuid,
    pub total_usage_value: u64,
    pub metrics_tracked: u32,
    pub quotas_exceeded: u32,
}

/// Database row for usage records
#[derive(FromRow, Debug, Clone)]
pub struct UsageRecordRow {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub metric: String,
    pub value: u64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

impl From<UsageRecordRow> for UsageRecord {
    fn from(row: UsageRecordRow) -> Self {
        let metric = match row.metric.as_str() {
            "storage_bytes" => UsageMetric::StorageBytes,
            "transfers" => UsageMetric::Transfers,
            "api_calls" => UsageMetric::ApiCalls,
            "active_users" => UsageMetric::ActiveUsers,
            "backups" => UsageMetric::Backups,
            "sync_operations" => UsageMetric::SyncOperations,
            _ => UsageMetric::StorageBytes, // default
        };

        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            user_id: None,
            metric,
            value: row.value,
            period_start: row.period_start,
            period_end: row.period_end,
            created_at: row.period_start, // simplified
        }
    }
}

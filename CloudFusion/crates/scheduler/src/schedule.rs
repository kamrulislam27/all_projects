//! Schedule definition and scheduled job tracking.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::cron::CronExpression;
use crate::error::SchedulerError;

/// A schedule definition that maps a cron expression to a job configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub id: Uuid,
    pub name: String,
    pub cron_expression: String,
    pub job_type: String,
    pub payload_template: serde_json::Value,
    pub workspace_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_run_at: Option<DateTime<Utc>>,
    pub next_run_at: Option<DateTime<Utc>>,
}

impl Schedule {
    /// Create a new schedule with validation
    pub fn new(
        id: Uuid,
        name: String,
        cron_expression: &str,
        job_type: String,
        payload_template: serde_json::Value,
        workspace_id: Option<Uuid>,
        user_id: Option<Uuid>,
    ) -> Result<Self, SchedulerError> {
        // Validate the cron expression
        CronExpression::parse(cron_expression)
            .map_err(|_| SchedulerError::InvalidCron(format!("Invalid cron: {}", cron_expression)))?;

        let now = Utc::now();
        let next_run = CronExpression::parse(cron_expression)
            .unwrap()
            .next_occurrence_after(now);

        Ok(Self {
            id,
            name,
            cron_expression: cron_expression.to_string(),
            job_type,
            payload_template,
            workspace_id,
            user_id,
            enabled: true,
            created_at: now,
            updated_at: now,
            last_run_at: None,
            next_run_at: next_run,
        })
    }

    /// Update the schedule with new values
    pub fn update(
        &mut self,
        name: Option<&str>,
        cron_expression: Option<&str>,
        job_type: Option<&str>,
        payload_template: Option<serde_json::Value>,
    ) -> Result<(), SchedulerError> {
        if let Some(n) = name {
            self.name = n.to_string();
        }

        if let Some(cron) = cron_expression {
            CronExpression::parse(cron)
                .map_err(|_| SchedulerError::InvalidCron(format!("Invalid cron: {}", cron)))?;
            self.cron_expression = cron.to_string();
            self.next_run_at = CronExpression::parse(cron)
                .unwrap()
                .next_occurrence_after(Utc::now());
        }

        if let Some(jt) = job_type {
            self.job_type = jt.to_string();
        }

        if let Some(pt) = payload_template {
            self.payload_template = pt;
        }

        self.updated_at = Utc::now();
        Ok(())
    }

    /// Mark the schedule as last_run at the given time
    pub fn mark_last_run(&mut self, run_time: DateTime<Utc>) {
        self.last_run_at = Some(run_time);
        self.next_run_at = CronExpression::parse(&self.cron_expression)
            .unwrap()
            .next_occurrence_after(run_time);
    }

    /// Calculate the next run time based on cron expression
    pub fn recalculate_next_run(&mut self) {
        if let Ok(cron) = CronExpression::parse(&self.cron_expression) {
            self.next_run_at = cron.next_occurrence_after(Utc::now());
        }
    }

    /// Check if the schedule should trigger now (or within a small window)
    pub fn should_trigger_now(&self, current_time: DateTime<Utc>) -> bool {
        if let Some(next) = self.next_run_at {
            // Trigger if next run is within 1 minute of current time
            current_time >= next && current_time < next + chrono::Duration::minutes(1)
        } else {
            false
        }
    }
}

/// A scheduled job execution with timing information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub schedule_name: String,
    pub triggered_at: DateTime<Utc>,
    pub execution_window_end: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub job_id: Option<Uuid>, // The actual job created from this scheduled job
    pub status: JobStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// Schedule statistics
#[derive(Debug, Clone)]
pub struct ScheduleStats {
    pub total: i64,
    pub enabled: i64,
    pub disabled: i64,
    pub scheduled_in_next_hour: i64,
    pub scheduled_in_next_day: i64,
}

/// Database row representation of a schedule
#[derive(FromRow, Debug, Clone)]
pub struct ScheduleRow {
    pub id: Uuid,
    pub name: String,
    pub cron_expression: String,
    pub job_type: String,
    pub payload_template: serde_json::Value,
    pub workspace_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_run_at: Option<DateTime<Utc>>,
    pub next_run_at: Option<DateTime<Utc>>,
}

impl From<ScheduleRow> for Schedule {
    fn from(row: ScheduleRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            cron_expression: row.cron_expression,
            job_type: row.job_type,
            payload_template: row.payload_template,
            workspace_id: row.workspace_id,
            user_id: row.user_id,
            enabled: row.enabled,
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_run_at: row.last_run_at,
            next_run_at: row.next_run_at,
        }
    }
}

/// Builder for creating schedules
pub struct ScheduleBuilder {
    id: Uuid,
    name: String,
    cron_expression: String,
    job_type: String,
    payload_template: serde_json::Value,
    workspace_id: Option<Uuid>,
    user_id: Option<Uuid>,
}

impl ScheduleBuilder {
    pub fn new(
        id: Uuid,
        name: String,
        cron_expression: &str,
        job_type: &str,
    ) -> Self {
        Self {
            id,
            name,
            cron_expression: cron_expression.to_string(),
            job_type: job_type.to_string(),
            payload_template: serde_json::json!({}),
            workspace_id: None,
            user_id: None,
        }
    }

    pub fn with_payload(mut self, payload_template: serde_json::Value) -> Self {
        self.payload_template = payload_template;
        self
    }

    pub fn for_workspace(mut self, workspace_id: Uuid) -> Self {
        self.workspace_id = Some(workspace_id);
        self
    }

    pub fn for_user(mut self, user_id: Uuid) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn build(self) -> Result<Schedule, SchedulerError> {
        Schedule::new(
            self.id,
            self.name,
            &self.cron_expression,
            self.job_type,
            self.payload_template,
            self.workspace_id,
            self.user_id,
        )
    }
}

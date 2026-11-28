//! Scheduler manager - coordinates schedule execution and job creation.

use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{error, info};

use chrono::Utc;
use database::DatabasePool;
use job_engine::{JobBuilder, JobQueue, JobType};
use uuid::Uuid;

use crate::cron::CronExpression;
use crate::error::SchedulerError;
use crate::schedule::{Schedule, ScheduleRow, ScheduleStats};

/// Manages scheduled jobs and their execution
pub struct SchedulerManager {
    pool: DatabasePool,
    job_queue: Arc<JobQueue>,
    is_running: Mutex<bool>,
    running_task: Mutex<Option<JoinHandle<()>>>,
}

impl SchedulerManager {
    /// Create a new scheduler manager
    pub fn new(pool: DatabasePool, job_queue: Arc<JobQueue>) -> Self {
        Self {
            pool,
            job_queue,
            is_running: Mutex::new(false),
            running_task: Mutex::new(None),
        }
    }

    /// Get the next schedule to run (sorted by next_run_at)
    pub async fn get_next_schedules(
        &self,
        limit: u32,
    ) -> Result<Vec<Schedule>, SchedulerError> {
        let schedules = sqlx::query_as::<_, ScheduleRow>(
            r#"
            SELECT * FROM schedules
            WHERE enabled = true AND next_run_at <= NOW()
            ORDER BY next_run_at ASC
            LIMIT $1
            "#,
        )
        .bind(limit as i64)
        .fetch_all(self.pool.pool())
        .await?;

        Ok(schedules.into_iter().map(|r| r.into()).collect())
    }

    /// List all schedules with filtering
    pub async fn list_schedules(
        &self,
        enabled_only: bool,
        workspace_id: Option<Uuid>,
    ) -> Result<Vec<Schedule>, SchedulerError> {
        let mut builder =
            sqlx::QueryBuilder::new("SELECT * FROM schedules WHERE 1=1");

        if enabled_only {
            builder.push(" AND enabled = true");
        }

        if let Some(wid) = workspace_id {
            builder.push(" AND workspace_id = ");
            builder.push_bind(wid);
        }

        builder.push(" ORDER BY created_at DESC");

        let schedules = builder
            .build_query_as::<ScheduleRow>()
            .fetch_all(self.pool.pool())
            .await?;

        Ok(schedules.into_iter().map(|r| r.into()).collect())
    }

    /// Get a schedule by ID
    pub async fn get_schedule(&self, id: Uuid) -> Result<Option<Schedule>, SchedulerError> {
        let row = sqlx::query_as::<_, ScheduleRow>("SELECT * FROM schedules WHERE id = $1")
            .bind(id)
            .fetch_optional(self.pool.pool())
            .await?;

        Ok(row.map(|r| r.into()))
    }

    /// Create a new schedule
    pub async fn create_schedule(
        &self,
        schedule: Schedule,
    ) -> Result<Uuid, SchedulerError> {
        let sql = r#"
            INSERT INTO schedules (
                id, name, cron_expression, job_type, payload_template,
                workspace_id, user_id, enabled, next_run_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (id) DO NOTHING
            RETURNING id
        "#;

        let result = sqlx::query_scalar::<_, Uuid>(sql)
            .bind(schedule.id)
            .bind(&schedule.name)
            .bind(&schedule.cron_expression)
            .bind(&schedule.job_type)
            .bind(&schedule.payload_template)
            .bind(schedule.workspace_id)
            .bind(schedule.user_id)
            .bind(schedule.enabled)
            .bind(schedule.next_run_at)
            .fetch_optional(self.pool.pool())
            .await?;

        match result {
            Some(id) => Ok(id),
            None => Err(SchedulerError::Duplicate(format!(
                "Schedule {} already exists",
                schedule.id
            ))),
        }
    }

    /// Update an existing schedule
    pub async fn update_schedule(
        &self,
        id: Uuid,
        updates: ScheduleUpdate,
    ) -> Result<bool, SchedulerError> {
        let sql = r#"
            UPDATE schedules
            SET name = COALESCE($1, name),
                cron_expression = COALESCE($2, cron_expression),
                job_type = COALESCE($3, job_type),
                payload_template = COALESCE($4, payload_template),
                enabled = COALESCE($5, enabled),
                updated_at = NOW()
            WHERE id = $6 AND (
                $1 IS NOT NULL OR $2 IS NOT NULL OR $3 IS NOT NULL OR $4 IS NOT NULL OR $5 IS NOT NULL
            )
            RETURNING TRUE
        "#;

        let cron_changed = updates.cron_expression.is_some();

        let result = sqlx::query_scalar::<_, bool>(sql)
            .bind(updates.name)
            .bind(updates.cron_expression)
            .bind(updates.job_type)
            .bind(updates.payload_template)
            .bind(updates.enabled)
            .bind(id)
            .fetch_one(self.pool.pool())
            .await?;

        // Recalculate next run time if cron changed
        if cron_changed {
            self.recalculate_next_run(id).await?;
        }

        Ok(result)
    }

    /// Delete a schedule
    pub async fn delete_schedule(&self, id: Uuid) -> Result<bool, SchedulerError> {
        let result = sqlx::query_scalar::<_, bool>(
            "DELETE FROM schedules WHERE id = $1 RETURNING TRUE",
        )
        .bind(id)
        .fetch_one(self.pool.pool())
        .await?;

        Ok(result)
    }

    /// Toggle schedule enabled/disabled state
    pub async fn toggle_enabled(
        &self,
        id: Uuid,
        enabled: bool,
    ) -> Result<bool, SchedulerError> {
        let result = sqlx::query_scalar::<_, bool>(
            r#"
            UPDATE schedules SET enabled = $1, updated_at = NOW() WHERE id = $2
            RETURNING TRUE
            "#,
        )
        .bind(enabled)
        .bind(id)
        .fetch_one(self.pool.pool())
        .await?;

        if enabled {
            self.recalculate_next_run(id).await?;
        }

        Ok(result)
    }

    /// Recalculate next run time for a schedule
    pub async fn recalculate_next_run(&self, id: Uuid) -> Result<(), SchedulerError> {
        let schedule = self
            .get_schedule(id)
            .await?
            .ok_or_else(|| SchedulerError::NotFound(format!("Schedule {} not found", id)))?;

        if let Ok(cron) = CronExpression::parse(&schedule.cron_expression) {
            let next = cron.next_occurrence_after(Utc::now());
            sqlx::query(
                "UPDATE schedules SET next_run_at = $1, updated_at = NOW() WHERE id = $2",
            )
            .bind(next)
            .bind(id)
            .execute(self.pool.pool())
            .await?;
        }

        Ok(())
    }

    /// Mark schedule as last run and compute next run time
    pub async fn mark_run(
        &self,
        id: Uuid,
        run_time: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), SchedulerError> {
        let schedule = self
            .get_schedule(id)
            .await?
            .ok_or_else(|| SchedulerError::NotFound(format!("Schedule {} not found", id)))?;

        if let Ok(cron) = CronExpression::parse(&schedule.cron_expression) {
            let next = cron.next_occurrence_after(run_time);
            sqlx::query(
                "UPDATE schedules SET last_run_at = $1, next_run_at = $2, updated_at = NOW() WHERE id = $3",
            )
            .bind(run_time)
            .bind(next)
            .bind(id)
            .execute(self.pool.pool())
            .await?;
        }

        Ok(())
    }

    /// Get schedule statistics
    pub async fn get_stats(&self) -> Result<ScheduleStats, SchedulerError> {
        let row = sqlx::query_as::<_, ScheduleStatsRow>(
            r#"
            SELECT
                COALESCE(COUNT(*), 0)::int AS total,
                COALESCE(SUM(CASE WHEN enabled THEN 1 ELSE 0 END), 0)::int AS enabled,
                COALESCE(SUM(CASE WHEN NOT enabled THEN 1 ELSE 0 END), 0)::int AS disabled,
                COALESCE(SUM(CASE WHEN next_run_at <= NOW() + INTERVAL '1 hour' THEN 1 ELSE 0 END), 0)::int AS in_hour,
                COALESCE(SUM(CASE WHEN next_run_at <= NOW() + INTERVAL '1 day' THEN 1 ELSE 0 END), 0)::int AS in_day
            FROM schedules
            "#,
        )
        .fetch_one(self.pool.pool())
        .await?;

        Ok(ScheduleStats {
            total: row.total as i64,
            enabled: row.enabled as i64,
            disabled: row.disabled as i64,
            scheduled_in_next_hour: row.in_hour as i64,
            scheduled_in_next_day: row.in_day as i64,
        })
    }

    /// Start the scheduler background task
    pub fn start(&self) -> JoinHandle<()> {
        let manager = Arc::new(self.clone());

        tokio::spawn(async move {
            let interval = std::time::Duration::from_secs(30); // Check every 30 seconds

            loop {
                if let Err(e) = Self::process_scheduled_jobs(&manager).await {
                    error!("Scheduler error: {}", e);
                }
                tokio::time::sleep(interval).await;
            }
        })
    }

    /// Process scheduled jobs that are due
    async fn process_scheduled_jobs(manager: &Arc<Self>) -> Result<(), SchedulerError> {
        let schedules = manager.get_next_schedules(100).await?;

        for schedule in schedules {
            info!(
                "Processing scheduled job: {} (next_run={:?})",
                schedule.name, schedule.next_run_at
            );

            // Create a job from the schedule
            let job_id = Uuid::new_v4();
            let job_type = match schedule.job_type.as_str() {
                "transfer" => JobType::Transfer,
                "sync" => JobType::Sync,
                "backup" => JobType::Backup,
                "cleanup" => JobType::Cleanup,
                other => JobType::Custom(other.to_string()),
            };

            let mut builder = JobBuilder::new(job_id, job_type);
            if let Some(wid) = schedule.workspace_id {
                builder = builder.for_workspace(wid);
            }
            if let Some(uid) = schedule.user_id {
                builder = builder.for_user(uid);
            }
            let job = builder
                .with_payload(schedule.payload_template.clone())
                .build();

            // Enqueue the job
            if manager.job_queue.enqueue(&job).await.is_ok() {
                // Update schedule last run time
                let _ = manager.mark_run(schedule.id, Utc::now()).await;
            }
        }

        Ok(())
    }

    /// Stop the scheduler background task
    pub async fn stop(&self) -> Result<(), SchedulerError> {
        let mut running = self.is_running.lock().await;
        if *running {
            let mut task = self.running_task.lock().await;
            if let Some(handle) = task.take() {
                handle.abort();
            }
            *running = false;
        }
        Ok(())
    }

    /// Check if the scheduler is running
    pub async fn is_running(&self) -> bool {
        *self.is_running.lock().await
    }

    /// Get count of scheduled jobs
    pub async fn scheduled_count(&self) -> Result<i64, SchedulerError> {
        let result = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM schedules WHERE enabled = true",
        )
        .fetch_one(self.pool.pool())
        .await?;
        Ok(result)
    }
}

impl Clone for SchedulerManager {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
            job_queue: Arc::clone(&self.job_queue),
            is_running: Mutex::new(false), // Always false on clone - task is independent
            running_task: Mutex::new(None),
        }
    }
}

/// Update fields for a schedule update operation
#[derive(Debug, Default)]
pub struct ScheduleUpdate {
    pub name: Option<String>,
    pub cron_expression: Option<String>,
    pub job_type: Option<String>,
    pub payload_template: Option<serde_json::Value>,
    pub enabled: Option<bool>,
}

impl ScheduleUpdate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    pub fn with_cron(mut self, cron: String) -> Self {
        self.cron_expression = Some(cron);
        self
    }

    pub fn with_job_type(mut self, job_type: String) -> Self {
        self.job_type = Some(job_type);
        self
    }

    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload_template = Some(payload);
        self
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }
}

/// Stats row for query
#[derive(sqlx::FromRow, Debug)]
struct ScheduleStatsRow {
    total: i32,
    enabled: i32,
    disabled: i32,
    in_hour: i32,
    in_day: i32,
}

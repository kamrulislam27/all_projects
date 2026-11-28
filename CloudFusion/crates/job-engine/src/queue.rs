//! Job queue implementation for persisting and managing jobs.

use chrono::Utc;
use serde_json::json;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::JobError;
use crate::job::{Job, JobId, JobMetadata, JobRow, JobType, Status};

/// In-memory job cache for fast access
pub struct JobQueue {
    pool: PgPool,
}

impl JobQueue {
    /// Create a new job queue with database connection
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Insert a new job into the database
    pub async fn enqueue(&self, job: &Job) -> Result<(), JobError> {
        let tags_json = serde_json::to_value(&job.metadata.tags)
            .map_err(|e| JobError::Internal(e.to_string()))?;
        let payload = serde_json::to_value(&job.payload)
            .map_err(|e| JobError::Internal(e.to_string()))?;
        let job_type = job.job_type.to_string();

        sqlx::query(
            r#"
            INSERT INTO jobs (
                id, job_type, payload, status, workspace_id, user_id,
                priority, max_retries, retry_delay_seconds, timeout_seconds, tags
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(job.id)
        .bind(&job_type)
        .bind(payload)
        .bind("waiting")
        .bind(job.metadata.workspace_id)
        .bind(job.metadata.user_id)
        .bind(job.metadata.priority)
        .bind(job.metadata.max_retries as i32)
        .bind(job.metadata.retry_delay_seconds as i64)
        .bind(job.metadata.timeout_seconds as i64)
        .bind(tags_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Get a job by ID
    pub async fn get_job(&self, id: JobId) -> Result<Option<Job>, JobError> {
        let row = sqlx::query_as::<_, JobRow>("SELECT * FROM jobs WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| r.into()))
    }

    /// Get the next waiting job (ordered by priority descending, then created_at ascending)
    pub async fn dequeue_next(&self) -> Result<Option<Job>, JobError> {
        let row = sqlx::query_as::<_, JobRow>(
            r#"
            SELECT * FROM jobs
            WHERE status = 'waiting'
            ORDER BY priority DESC, created_at ASC
            LIMIT 1
            FOR UPDATE SKIP LOCKED
            "#,
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.into()))
    }

    /// Update job status
    pub async fn update_status(
        &self,
        id: JobId,
        new_status: &str,
    ) -> Result<(), JobError> {
        sqlx::query("UPDATE jobs SET status = $1 WHERE id = $2")
            .bind(new_status)
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Mark job as running and set started_at
    pub async fn start_job(&self, id: JobId) -> Result<(), JobError> {
        sqlx::query(
            r#"
            UPDATE jobs
            SET status = 'running', started_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Mark job as completed and set completed_at
    pub async fn complete_job(&self, id: JobId) -> Result<(), JobError> {
        sqlx::query(
            r#"
            UPDATE jobs
            SET status = 'completed', completed_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Mark job as failed with error message
    pub async fn fail_job(
        &self,
        id: JobId,
        error_message: &str,
        retry_count: u32,
    ) -> Result<bool, JobError> {
        let status: String = sqlx::query_scalar(
            r#"
            UPDATE jobs
            SET status = CASE
                WHEN retry_count < max_retries THEN 'waiting'
                ELSE 'failed'
            END,
            completed_at = NOW(),
            error_message = $2,
            retry_count = $3
            WHERE id = $1
            RETURNING status
            "#,
        )
        .bind(id)
        .bind(error_message)
        .bind(retry_count as i32)
        .fetch_one(&self.pool)
        .await?;

        Ok(status == "waiting")
    }

    /// Cancel a job (only if waiting or running)
    pub async fn cancel_job(&self, id: JobId) -> Result<bool, JobError> {
        let result = sqlx::query(
            r#"
            UPDATE jobs
            SET status = 'cancelled', completed_at = NOW()
            WHERE id = $1 AND status IN ('waiting', 'running')
            RETURNING id IS NOT NULL AS cancelled
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.try_get::<bool, _>("cancelled").unwrap_or(false))
    }

    /// Get job statistics by workspace
    pub async fn get_workspace_stats(
        &self,
        workspace_id: Uuid,
    ) -> Result<JobStats, JobError> {
        let row = sqlx::query_as::<_, JobStatsRow>(
            r#"
            SELECT
                COALESCE(SUM(CASE WHEN status = 'waiting' THEN 1 ELSE 0 END), 0)::int AS waiting,
                COALESCE(SUM(CASE WHEN status = 'running' THEN 1 ELSE 0 END), 0)::int AS running,
                COALESCE(SUM(CASE WHEN status = 'completed' THEN 1 ELSE 0 END), 0)::int AS completed,
                COALESCE(SUM(CASE WHEN status = 'failed' THEN 1 ELSE 0 END), 0)::int AS failed,
                COALESCE(SUM(CASE WHEN status = 'cancelled' THEN 1 ELSE 0 END), 0)::int AS cancelled
            FROM jobs
            WHERE workspace_id = $1
            "#,
        )
        .bind(workspace_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(JobStats {
            waiting: row.waiting as i64,
            running: row.running as i64,
            completed: row.completed as i64,
            failed: row.failed as i64,
            cancelled: row.cancelled as i64,
        })
    }

    /// List jobs with filtering and pagination
    pub async fn list_jobs(
        &self,
        workspace_id: Option<Uuid>,
        status: Option<&str>,
        job_type: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Job>, JobError> {
        let mut builder = sqlx::QueryBuilder::new("SELECT * FROM jobs WHERE 1=1");

        if let Some(wid) = workspace_id {
            builder.push(" AND workspace_id = ");
            builder.push_bind(wid);
        }

        if let Some(st) = status {
            builder.push(" AND status = ");
            builder.push_bind(st);
        }

        if let Some(jt) = job_type {
            builder.push(" AND job_type = ");
            builder.push_bind(jt);
        }

        builder.push(" ORDER BY created_at DESC LIMIT ");
        builder.push_bind(limit as i64);
        builder.push(" OFFSET ");
        builder.push_bind(offset as i64);

        let rows = builder
            .build_query_as::<JobRow>()
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    /// Delete old completed jobs (cleanup utility)
    pub async fn cleanup_old_jobs(
        &self,
        older_than_days: i64,
    ) -> Result<u64, JobError> {
        let result = sqlx::query(
            r#"
            DELETE FROM jobs
            WHERE completed_at < NOW() - make_interval(days => $1)
            "#,
        )
        .bind(older_than_days)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}

/// Job statistics summary
#[derive(Debug, Clone)]
pub struct JobStats {
    pub waiting: i64,
    pub running: i64,
    pub completed: i64,
    pub failed: i64,
    pub cancelled: i64,
}

/// Row for job stats query
#[derive(sqlx::FromRow, Debug)]
struct JobStatsRow {
    waiting: i32,
    running: i32,
    completed: i32,
    failed: i32,
    cancelled: i32,
}

/// Builder for creating jobs with common options
pub struct JobBuilder {
    id: Uuid,
    job_type: JobType,
    payload: serde_json::Value,
    workspace_id: Option<Uuid>,
    user_id: Option<Uuid>,
    priority: i32,
    max_retries: u32,
    timeout_seconds: u64,
}

impl JobBuilder {
    pub fn new(id: Uuid, job_type: JobType) -> Self {
        Self {
            id,
            job_type,
            payload: json!({}),
            workspace_id: None,
            user_id: None,
            priority: 5,
            max_retries: 3,
            timeout_seconds: 3600,
        }
    }

    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = payload;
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

    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    pub fn with_timeout(mut self, timeout_seconds: u64) -> Self {
        self.timeout_seconds = timeout_seconds;
        self
    }

    pub fn build(self) -> Job {
        let metadata = JobMetadata {
            workspace_id: self.workspace_id,
            user_id: self.user_id,
            priority: self.priority,
            max_retries: self.max_retries,
            retry_delay_seconds: 60,
            timeout_seconds: self.timeout_seconds,
            tags: vec![],
        };

        Job {
            id: self.id,
            job_type: self.job_type,
            payload: self.payload,
            status: Status::Waiting,
            metadata,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            error_message: None,
            retry_count: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_job_builder() {
        let id = Uuid::new_v4();
        let job = JobBuilder::new(id, JobType::Transfer)
            .for_workspace(Uuid::new_v4())
            .with_priority(10)
            .build();

        assert_eq!(job.id, id);
        assert_eq!(job.metadata.priority, 10);
        assert!(job.metadata.workspace_id.is_some());
    }

    #[test]
    fn test_job_transition() {
        let job = Job::new(Uuid::new_v4(), JobType::Transfer, json!({}));
        assert_eq!(job.status, Status::Waiting);

        // Simulate starting
        let mut job = job.clone();
        job.start();
        assert_eq!(job.status, Status::Running);
    }
}

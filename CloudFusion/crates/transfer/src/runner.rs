//! Transfer runner - executes transfers in background.

use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{error, info};

use database::DatabasePool;
use job_engine::{JobQueue, JobType};

use crate::error::TransferError;
use crate::operations::TransferOperations;
use crate::types::{TransferLocation, TransferOptions, TransferStatus};
use uuid::Uuid;

/// Background transfer runner
pub struct TransferRunner {
    operations: Arc<TransferOperations>,
    job_queue: Arc<JobQueue>,
    pool: DatabasePool,
    running_transfers: Mutex<Vec<JoinHandle<()>>>,
}

impl TransferRunner {
    /// Create a new transfer runner
    pub fn new(
        operations: Arc<TransferOperations>,
        job_queue: Arc<JobQueue>,
        pool: DatabasePool,
    ) -> Self {
        Self {
            operations,
            job_queue,
            pool,
            running_transfers: Mutex::new(Vec::new()),
        }
    }

    /// Enqueue a transfer job
    pub async fn enqueue_transfer(
        &self,
        source: TransferLocation,
        destination: TransferLocation,
        options: TransferOptions,
    ) -> Result<Uuid, TransferError> {
        let id = Uuid::new_v4();

        // Create a transfer job record in database
        let source_provider = source.provider.to_string();
        let dest_provider = destination.provider.to_string();
        let options_json =
            serde_json::to_value(&options).map_err(|e| TransferError::Internal(e.to_string()))?;

        let inserted = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO transfers (
                id, source_provider, source_path, dest_provider, dest_path, options_json, status
            ) VALUES ($1, $2, $3, $4, $5, $6, 'waiting')
            ON CONFLICT (id) DO NOTHING
            RETURNING id
            "#,
        )
        .bind(id)
        .bind(&source_provider)
        .bind(&source.path)
        .bind(&dest_provider)
        .bind(&destination.path)
        .bind(options_json)
        .fetch_optional(self.pool.pool())
        .await?;

        let id = inserted.unwrap_or(id);

        // Also create a job in the job queue for background processing
        let job = job_engine::JobBuilder::new(id, JobType::Transfer)
            .with_payload(serde_json::json!({
                "source": {
                    "provider": source_provider,
                    "path": source.path,
                },
                "destination": {
                    "provider": dest_provider,
                    "path": destination.path,
                },
                "options": options,
            }))
            .build();

        self.job_queue.enqueue(&job).await?;

        Ok(id)
    }

    /// Start transfer execution for a specific job
    pub async fn start_transfer(
        &self,
        id: Uuid,
        source: TransferLocation,
        destination: TransferLocation,
        options: TransferOptions,
    ) -> Result<JoinHandle<()>, TransferError> {
        let runner = Arc::new(self.clone());

        let handle = tokio::spawn(async move {
            Self::execute_transfer_impl(runner, id, source, destination, options).await;
        });

        // JoinHandle cannot be cloned; track completion via the spawned task itself.
        // Callers that need the handle receive it; running count uses is_finished cleanup.
        Ok(handle)
    }

    /// Execute transfer implementation
    async fn execute_transfer_impl(
        runner: Arc<Self>,
        id: Uuid,
        source: TransferLocation,
        destination: TransferLocation,
        options: TransferOptions,
    ) {
        info!("Starting transfer {} -> {}", source.path, destination.path);

        let pool = runner.pool.clone();
        let progress_id = id;
        let result = runner
            .operations
            .execute_transfer(
                &source,
                &destination,
                &options,
                Some(Box::new(move |progress| {
                    // Fire-and-forget progress update
                    let pool = pool.clone();
                    tokio::spawn(async move {
                        let _ = sqlx::query(
                            "UPDATE transfers SET progress_percent = $1 WHERE id = $2",
                        )
                        .bind(progress)
                        .bind(progress_id)
                        .execute(pool.pool())
                        .await;
                    });
                })),
            )
            .await;

        match result {
            Ok(r) => {
                info!("Transfer {} completed: {} bytes", id, r.bytes_transferred);

                // Update transfer status in database
                let _ = sqlx::query(
                    "UPDATE transfers SET status = 'completed', bytes_transferred = $1, files_processed = $2, completed_at = NOW() WHERE id = $3",
                )
                .bind(r.bytes_transferred as i64)
                .bind(r.files_processed as i32)
                .bind(id)
                .execute(runner.pool.pool())
                .await;

                // Mark job as completed in job queue
                let _ = runner.job_queue.complete_job(id).await;
            }
            Err(e) => {
                error!("Transfer {} failed: {}", id, e);

                // Update transfer status in database
                let _ = sqlx::query(
                    "UPDATE transfers SET status = 'failed', error_message = $1 WHERE id = $2",
                )
                .bind(e.to_string())
                .bind(id)
                .execute(runner.pool.pool())
                .await;

                // Mark job as failed in job queue
                let _ = runner.job_queue.fail_job(id, &e.to_string(), 0).await;
            }
        }

        // Remove from running transfers
        let mut transfers = runner.running_transfers.lock().await;
        transfers.retain(|h| !h.is_finished());
    }

    /// Get status of a transfer
    pub async fn get_transfer_status(&self, id: Uuid) -> Result<TransferStatus, TransferError> {
        let row = sqlx::query_scalar::<_, String>("SELECT status FROM transfers WHERE id = $1")
            .bind(id)
            .fetch_optional(self.pool.pool())
            .await?;

        match row {
            Some(status) => Ok(parse_status(&status)),
            None => Err(TransferError::SourceNotFound(format!(
                "Transfer {} not found",
                id
            ))),
        }
    }

    /// Cancel a transfer
    pub async fn cancel_transfer(&self, id: Uuid) -> Result<bool, TransferError> {
        let result = sqlx::query_scalar::<_, bool>(
            "UPDATE transfers SET status = 'cancelled', completed_at = NOW() WHERE id = $1 AND status IN ('waiting', 'running') RETURNING TRUE",
        )
        .bind(id)
        .fetch_one(self.pool.pool())
        .await?;

        Ok(result)
    }

    /// Get list of running transfers
    pub async fn get_running_count(&self) -> usize {
        self.running_transfers.lock().await.len()
    }
}

impl Clone for TransferRunner {
    fn clone(&self) -> Self {
        Self {
            operations: Arc::clone(&self.operations),
            job_queue: Arc::clone(&self.job_queue),
            pool: self.pool.clone(),
            running_transfers: Mutex::new(Vec::new()),
        }
    }
}

/// Parse status string to TransferStatus enum
fn parse_status(status: &str) -> TransferStatus {
    match status {
        "waiting" => TransferStatus::Waiting,
        "queued" => TransferStatus::Queued,
        "running" => TransferStatus::Running,
        "paused" => TransferStatus::Paused,
        "completed" => TransferStatus::Completed,
        "failed" => TransferStatus::Failed,
        "cancelled" => TransferStatus::Cancelled,
        _ => TransferStatus::Waiting,
    }
}

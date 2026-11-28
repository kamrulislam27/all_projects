//! Job executor for running jobs in background threads.

use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{error, info, warn};

use crate::error::JobError;
use crate::queue::JobQueue;
use crate::job::{Job, JobId, JobType};

/// Callback type for job execution handlers
pub type JobHandler = Arc<dyn Fn(&Job) -> Result<(), String> + Send + Sync + 'static>;

/// Registry of job type handlers
pub struct HandlerRegistry {
    handlers: Mutex<std::collections::HashMap<JobType, JobHandler>>,
}

impl HandlerRegistry {
    pub fn new() -> Self {
        Self {
            handlers: Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Register a handler for a job type
    pub async fn register(
        &self,
        job_type: JobType,
        handler: JobHandler,
    ) {
        let mut registry = self.handlers.lock().await;
        registry.insert(job_type, handler);
    }

    /// Get handler for a job type
    pub async fn get_handler(&self, job_type: &JobType) -> Option<JobHandler> {
        let registry = self.handlers.lock().await;
        registry.get(job_type).cloned()
    }
}

impl Default for HandlerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Job executor that runs jobs using registered handlers
pub struct JobExecutor {
    queue: Arc<JobQueue>,
    registry: Arc<HandlerRegistry>,
    running_jobs: Arc<Mutex<std::collections::HashMap<JobId, JoinHandle<()>>>>,
}

impl JobExecutor {
    /// Create a new executor with queue and handler registry
    pub fn new(
        queue: Arc<JobQueue>,
        registry: Arc<HandlerRegistry>,
    ) -> Self {
        Self {
            queue,
            registry,
            running_jobs: Arc::new(Mutex::new(std::collections::HashMap::new())),
        }
    }

    /// Start the executor loop - continuously poll for and process jobs
    pub fn start(&self) -> JoinHandle<()> {
        let queue = Arc::clone(&self.queue);
        let registry = Arc::clone(&self.registry);
        let running_jobs = Arc::clone(&self.running_jobs);

        tokio::spawn(async move {
            let interval = std::time::Duration::from_secs(1);
            loop {
                Self::process_next(&queue, &registry, &running_jobs).await;
                tokio::time::sleep(interval).await;
            }
        })
    }

    /// Process one job from the queue
    async fn process_next(
        queue: &Arc<JobQueue>,
        registry: &Arc<HandlerRegistry>,
        running_jobs: &Arc<Mutex<std::collections::HashMap<JobId, JoinHandle<()>>>>,
    ) {
        // Get next waiting job
        let job = queue.dequeue_next().await;

        let job = match job {
            Ok(Some(j)) => j,
            Ok(None) => return, // No jobs available
            Err(e) => {
                error!("Failed to dequeue job: {}", e);
                return;
            }
        };

        info!(
            "Processing job {}: type={}, priority={}",
            job.id, job.job_type, job.metadata.priority
        );

        // Start the job in database
        if let Err(e) = queue.start_job(job.id).await {
            error!("Failed to mark job as running: {}", e);
            return;
        }

        // Get handler for this job type
        let handler = registry.get_handler(&job.job_type).await;

        match handler {
            Some(h) => {
                let job_id = job.id;
                let queue_clone = Arc::clone(queue);
                let running_clone = Arc::clone(running_jobs);

                let handle = tokio::spawn(async move {
                    Self::execute_job(&queue_clone, &job, h, &running_clone).await;
                });

                // Track running job
                let mut jobs = running_jobs.lock().await;
                jobs.insert(job_id, handle);
            }
            None => {
                warn!("No handler registered for job type: {}", job.job_type);
                if let Err(e) = queue
                    .fail_job(
                        job.id,
                        &format!("No handler for type: {}", job.job_type),
                        job.retry_count,
                    )
                    .await
                {
                    error!("Failed to mark job as failed: {}", e);
                }
            }
        }
    }

    /// Execute a single job with the provided handler
    async fn execute_job(
        queue: &Arc<JobQueue>,
        job: &Job,
        handler: JobHandler,
        running_jobs: &Arc<Mutex<std::collections::HashMap<JobId, JoinHandle<()>>>>,
    ) {
        let job_id = job.id;

        // Execute the handler (synchronous callback)
        let result = {
            let job_owned = job.clone();
            let h = Arc::clone(&handler);
            tokio::task::spawn_blocking(move || h(&job_owned))
                .await
                .unwrap_or_else(|e| Err(format!("Task join error: {}", e)))
        };

        // Update job status based on result
        match result {
            Ok(()) => {
                info!("Job {} completed successfully", job_id);
                if let Err(e) = queue.complete_job(job_id).await {
                    error!("Failed to mark job as completed: {}", e);
                }
            }
            Err(error_msg) => {
                warn!("Job {} failed: {}", job_id, error_msg);

                // Check if retry is needed
                let will_retry = queue.fail_job(job_id, &error_msg, job.retry_count).await;

                match will_retry {
                    Ok(true) => {
                        info!(
                            "Job {} scheduled for retry (attempt {}/{})",
                            job_id,
                            job.retry_count + 1,
                            job.metadata.max_retries
                        );
                    }
                    Ok(false) => {
                        error!("Job {} failed permanently after all retries", job_id);
                    }
                    Err(e) => {
                        error!("Failed to update job status: {}", e);
                    }
                }
            }
        }

        // Remove from running jobs
        let mut jobs = running_jobs.lock().await;
        jobs.remove(&job_id);
    }

    /// Cancel a running or waiting job
    pub async fn cancel(&self, job_id: JobId) -> Result<(), JobError> {
        self.queue.cancel_job(job_id).await?;
        Ok(())
    }

    /// Get count of currently running jobs
    pub async fn running_jobs_count(&self) -> usize {
        self.running_jobs.lock().await.len()
    }

    /// Stop the executor and wait for running jobs to complete
    pub async fn stop(&self, timeout_secs: u64) {
        let mut running = self.running_jobs.lock().await;
        let handles: Vec<_> = running.drain().collect();

        info!("Stopping executor, waiting for {} jobs to complete", handles.len());

        for (_, handle) in handles {
            if let Err(e) = tokio::time::timeout(
                std::time::Duration::from_secs(timeout_secs),
                handle,
            )
            .await
            {
                warn!("Job did not complete within timeout: {:?}", e);
            }
        }

        info!("Executor stopped");
    }
}

/// Utility to create a job payload builder
pub mod payload {
    use serde_json::json;

    /// Create transfer job payload
    pub fn transfer(
        source_path: &str,
        dest_path: &str,
        source_provider: &str,
        dest_provider: &str,
    ) -> serde_json::Value {
        json!({
            "source": {
                "path": source_path,
                "provider": source_provider,
            },
            "destination": {
                "path": dest_path,
                "provider": dest_provider,
            },
            "options": {
                "recursive": true,
                "overwrite": false,
            }
        })
    }

    /// Create sync job payload
    pub fn sync(
        source_path: &str,
        dest_path: &str,
        provider: &str,
    ) -> serde_json::Value {
        json!({
            "source": {
                "path": source_path,
                "provider": provider,
            },
            "destination": {
                "path": dest_path,
                "provider": provider,
            },
            "options": {
                "bidirectional": true,
                "conflict_resolution": "newest",
            }
        })
    }

    /// Create backup job payload
    pub fn backup(
        source_path: &str,
        destination_provider: &str,
        destination_path: &str,
        schedule: &str, // e.g., "daily" or cron expression
    ) -> serde_json::Value {
        json!({
            "source": {
                "path": source_path,
            },
            "destination": {
                "provider": destination_provider,
                "path": destination_path,
            },
            "schedule": schedule,
            "options": {
                "incremental": true,
                "compression": "gzip",
            }
        })
    }
}

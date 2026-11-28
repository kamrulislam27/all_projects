//! Sync runner - background execution of sync jobs.

use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{error, info};

use crate::conflict_resolution::{ConflictResolutionPolicy, ConflictResolver};
use crate::error::SyncError;
use crate::operations::{SyncOperations, SyncOptions, TransferLocation};

/// Background sync runner
pub struct SyncRunner {
    operations: Arc<SyncOperations>,
    running: Mutex<Vec<JoinHandle<()>>>,
}

impl SyncRunner {
    pub fn new() -> Self {
        Self {
            operations: Arc::new(SyncOperations::new()),
            running: Mutex::new(Vec::new()),
        }
    }

    /// Start a sync job in the background
    pub async fn start_sync(
        &self,
        source: TransferLocation,
        destination: TransferLocation,
        options: SyncOptions,
        policy: ConflictResolutionPolicy,
    ) -> Result<(), SyncError> {
        let operations = Arc::clone(&self.operations);
        let resolver = Arc::new(ConflictResolver::new(policy));

        let handle = tokio::spawn(async move {
            match operations
                .sync(&source, &destination, &options, resolver)
                .await
            {
                Ok(diff) => {
                    info!(
                        "Sync completed: update={}, copy={}, conflicts={}",
                        diff.files_to_update,
                        diff.files_to_copy,
                        diff.conflicts.len()
                    );
                }
                Err(e) => {
                    error!("Sync failed: {}", e);
                }
            }
        });

        self.running.lock().await.push(handle);
        Ok(())
    }

    /// Count of in-flight sync tasks
    pub async fn running_count(&self) -> usize {
        let mut tasks = self.running.lock().await;
        tasks.retain(|h| !h.is_finished());
        tasks.len()
    }

    /// Wait for all running syncs to finish
    pub async fn wait_all(&self) {
        let handles: Vec<_> = {
            let mut tasks = self.running.lock().await;
            tasks.drain(..).collect()
        };
        for handle in handles {
            let _ = handle.await;
        }
    }
}

impl Default for SyncRunner {
    fn default() -> Self {
        Self::new()
    }
}

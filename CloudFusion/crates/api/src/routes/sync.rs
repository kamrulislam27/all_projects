//! Synchronization routes.

use axum::{routing::{get, post}, Router};
use database::DatabasePool;

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_sync_jobs).post(create_sync_job))
        .route("/{id}", get(get_sync_job).delete(cancel_sync_job))
        .route("/{id}/dry-run", post(dry_run))
}

async fn list_sync_jobs() -> &'static str {
    "[]"
}

async fn create_sync_job() -> &'static str {
    "{}"
}

async fn get_sync_job() -> &'static str {
    "{}"
}

async fn cancel_sync_job() -> &'static str {
    "ok"
}

async fn dry_run() -> &'static str {
    "{}"
}
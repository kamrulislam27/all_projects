//! Backup routes.

use axum::{routing::{get, post}, Router};
use database::DatabasePool;

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_backups).post(create_backup))
        .route("/{id}", get(get_backup).delete(cancel_backup))
        .route("/{id}/restore", post(restore_backup))
        .route("/{id}/verify", post(verify_backup))
}

async fn list_backups() -> &'static str {
    "[]"
}

async fn create_backup() -> &'static str {
    "{}"
}

async fn get_backup() -> &'static str {
    "{}"
}

async fn cancel_backup() -> &'static str {
    "ok"
}

async fn restore_backup() -> &'static str {
    "{}"
}

async fn verify_backup() -> &'static str {
    "{}"
}
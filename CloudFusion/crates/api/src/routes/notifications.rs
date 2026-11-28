//! Notification routes.

use axum::{routing::{get, post}, Router};
use database::DatabasePool;

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_notifications))
        .route("/{id}/read", post(mark_read))
        .route("/read-all", post(mark_all_read))
}

async fn list_notifications() -> &'static str {
    "[]"
}

async fn mark_read() -> &'static str {
    "ok"
}

async fn mark_all_read() -> &'static str {
    "ok"
}
//! Desktop device routes.

use axum::{routing::{get, post}, Router};
use database::DatabasePool;

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_devices).post(register_device))
        .route("/{id}", get(get_device).delete(revoke_device))
        .route("/{id}/heartbeat", post(heartbeat))
}

async fn list_devices() -> &'static str {
    "[]"
}

async fn register_device() -> &'static str {
    "{}"
}

async fn get_device() -> &'static str {
    "{}"
}

async fn revoke_device() -> &'static str {
    "ok"
}

async fn heartbeat() -> &'static str {
    "ok"
}
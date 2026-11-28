//! Transfer job routes.

use axum::{routing::{get, post}, Router};
use database::DatabasePool;

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_transfers).post(create_transfer))
        .route("/{id}", get(get_transfer).delete(cancel_transfer))
        .route("/{id}/retry", post(retry_transfer))
}

async fn list_transfers() -> &'static str {
    "[]"
}

async fn create_transfer() -> &'static str {
    "{}"
}

async fn get_transfer() -> &'static str {
    "{}"
}

async fn cancel_transfer() -> &'static str {
    "ok"
}

async fn retry_transfer() -> &'static str {
    "{}"
}
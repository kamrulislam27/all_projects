//! Health check routes.

use axum::{routing::get, Json, Router};
use serde::Serialize;
use database::DatabasePool;

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(hello))
        .route("/live", get(live))
        .route("/ready", get(ready))
}

pub async fn hello() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

pub async fn live() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "alive",
        version: env!("CARGO_PKG_VERSION"),
    })
}

pub async fn ready() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ready",
        version: env!("CARGO_PKG_VERSION"),
    })
}
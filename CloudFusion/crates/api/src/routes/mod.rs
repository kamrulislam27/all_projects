//! API route registration.

use axum::Router;
use axum::routing::get;
use database::DatabasePool;

use crate::middleware;

pub mod auth;
pub mod workspaces;
pub mod accounts;
pub mod files;
pub mod transfers;
pub mod sync;
pub mod backups;
pub mod devices;
pub mod notifications;
pub mod features;
pub mod health;

/// Build the full `/api/v1` router.
pub fn build_router(pool: DatabasePool) -> Router {
    Router::new()
        .nest("/api/v1", api_v1(pool))
}

fn api_v1(pool: DatabasePool) -> Router {
    let router = Router::new()
        .nest("/auth", auth::router())
        .nest("/workspaces", workspaces::router())
        .nest("/accounts", accounts::router())
        .nest("/files", files::router())
        .nest("/transfers", transfers::router())
        .nest("/sync", sync::router())
        .nest("/backups", backups::router())
        .nest("/devices", devices::router())
        .nest("/notifications", notifications::router())
        .nest("/features", features::router())
        .nest("/health", health::router())
        .route("/usage", get(health::hello))
        .with_state(pool);

    middleware::with_request_context(router)
}

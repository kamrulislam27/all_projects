//! HTTP API layer for CloudFusion (Axum router, handlers, middleware).

pub mod routes;
pub mod middleware;
pub mod error;
pub mod oauth;

pub use routes::build_router;
pub use error::ApiError;

//! Main entry point - CloudFusion backend API server (minimal working version)

use axum::{Router, routing::get};
use std::sync::Arc;
use tracing_subscriber;

mod config;
mod db;
mod routes;
mod state;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Initialize logging
    tracing_subscriber::fmt().init();

    // Load configuration
    let config = config::Config::load()?;
    tracing::info!("Configuration loaded: {}", config.env);

    // Create database connection pool
    let pool = db::create_pool(&config.database_url).await?;
    tracing::info!("Database connected");

    // Run migrations
    if let Err(e) = db::init_db(&pool).await {
        tracing::warn!("Migration failed: {}. Server will run without tables", e);
    } else {
        tracing::info!("Migrations applied successfully");
    }

    // Create application state (wrapped in Arc for Axum)
    let app_state = Arc::new(state::AppState {
        db_pool: pool,
        version: "0.1.0".to_string(),
        token_manager: None,
    });

    // Build router with health endpoint only (OAuth routes temporarily disabled)
    let app = Router::new()
        .route("/api/v1/health", get(routes::health::health_check))
        .with_state(app_state);

    // Start server
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], config.port));
    
    tracing::info!("Starting CloudFusion backend on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

//! CloudFusion API server entry point.

use api::build_router;
use database::DatabasePool;
use std::env;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = DatabasePool::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    pool.run_migrations()
        .await
        .expect("Failed to run database migrations");

    let app = build_router(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind to address");

    tracing::info!("CloudFusion API server listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.expect("Server failed");
}

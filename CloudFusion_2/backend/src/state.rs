//! Application state - Shared data across all routes

use sqlx::{Pool, Sqlite};
use std::sync::Arc;
use crate::services::token_manager::TokenManager;

/// Application state structure for Axum middleware
#[derive(Clone)]
pub struct AppState {
    pub db_pool: Pool<Sqlite>,
    pub version: String,
    pub token_manager: Option<Arc<TokenManager>>,
}

/// Create application state instance
pub fn create_app_state(pool: Pool<Sqlite>) -> AppState {
    let token_manager = Arc::new(TokenManager::new(pool.clone()));
    
    AppState {
        db_pool: pool,
        version: "0.1.0".to_string(),
        token_manager: Some(token_manager),
    }
}

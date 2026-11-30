//! Health check endpoints

use axum::{Json, extract::State};
use crate::state::AppState;

pub async fn health_check(State(_state): State<AppState>) -> Json<&'static str> {
    Json("ok")
}

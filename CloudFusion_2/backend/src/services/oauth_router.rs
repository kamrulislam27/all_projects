//! OAuth Router Service - Routes requests to appropriate provider implementations

use axum::{Json, extract::{State, Path}, http::StatusCode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::state::AppState;

/// Supported OAuth providers
#[derive(Debug, Clone, PartialEq)]
pub enum Provider {
    GoogleDrive,
    OneDrive,
    Dropbox,
}

impl std::fmt::Display for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Provider::GoogleDrive => write!(f, "google_drive"),
            Provider::OneDrive => write!(f, "onedrive"),
            Provider::Dropbox => write!(f, "dropbox"),
        }
    }
}

/// OAuth token status response structure
#[derive(Debug, Serialize)]
pub struct TokenStatusResponse {
    pub provider: String,
    pub connected: bool,
    pub expires_at: Option<String>,
    pub scopes: Vec<String>,
}

/// OAuth configuration request (for initial setup)
#[derive(Debug, Deserialize)]
pub struct ProviderConfigRequest {
    pub provider: String,
    pub client_id: String,
    pub client_secret: String,
}

/// Route initialization for OAuth endpoints (at /oauth path)
pub fn oauth_routes() -> axum::Router<Arc<AppState>> {
    use axum::routing::{get as get_method, post as post_method};

    axum::Router::new()
        .route("/status", get_method(get_token_status))
        .route("/connect/{provider}", post_method(connect_with_provider))
        .route("/disconnect/{provider}", post_method(disconnect_from_provider))
}

/// Get OAuth token status for current user (mock data for testing)
pub async fn get_token_status(
    State(state): State<Arc<AppState>>,
) -> Json<Vec<TokenStatusResponse>> {
    let mut responses = Vec::new();

    // Return mock connected status for all providers
    for provider_name in ["google_drive", "onedrive", "dropbox"] {
        responses.push(TokenStatusResponse {
            provider: provider_name.to_string(),
            connected: true, // Placeholder
            expires_at: Some("2026-12-01T00:00:00Z".to_string()),
            scopes: vec!["drive.readonly".to_string()],
        });
    }

    Json(responses)
}

/// Handle OAuth connect request (initiate authorization flow)
pub async fn connect_with_provider(
    State(state): State<Arc<AppState>>,
    path: Path<String>,
    Json(payload): Json<ProviderConfigRequest>,
) -> Result<Json<&'static str>, StatusCode> {
    let provider_name = path.0;

    // Validate provider name
    if !["google_drive", "onedrive", "dropbox"].contains(&provider_name.as_str()) {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Validate client_id and client_secret format (placeholder)
    if payload.client_id.len() < 5 || payload.client_secret.len() < 5 {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(Json("OAuth initiation started"))
}

/// Handle disconnect request (revoke token)
pub async fn disconnect_from_provider(
    State(state): State<Arc<AppState>>,
    path: Path<String>,
) -> Result<Json<&'static str>, StatusCode> {
    let provider_name = path.0;

    // TODO: Revoke token with provider and delete from database
    
    Ok(Json("Provider disconnected"))
}

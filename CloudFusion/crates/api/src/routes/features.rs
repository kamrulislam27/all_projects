//! Feature flags and capabilities API.

use axum::{extract::State, routing::{get, post}, Json, Router};
use database::DatabasePool;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::error::ApiError;
use axum::http::StatusCode;

#[derive(Serialize)]
pub struct FeatureFlag {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct EnableFeatureRequest {
    pub feature_name: String,
}

#[derive(Serialize)]
pub struct FeatureCapabilities {
    pub features: Vec<String>,
    pub max_transfer_size_bytes: i64,
    pub sync_enabled: bool,
    pub backup_enabled: bool,
    pub webdav_support: bool,
    pub multi_provider_sync: bool,
}

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_features))
        .route("/status/{name}", get(get_feature_status))
        .route("/capabilities", get(get_capabilities))
        .route("/enable", post(enable_feature))
}

async fn list_features(State(_db): State<DatabasePool>) -> Result<Json<Vec<FeatureFlag>>, ApiError> {
    let features = vec![
        FeatureFlag {
            id: Uuid::new_v4().to_string(),
            name: "cloud_transfer".to_string(),
            enabled: true,
            description: Some("Enable cloud-to-cloud transfer operations".to_string()),
        },
        FeatureFlag {
            id: Uuid::new_v4().to_string(),
            name: "local_to_cloud".to_string(),
            enabled: true,
            description: Some("Enable local machine to cloud sync".to_string()),
        },
        FeatureFlag {
            id: Uuid::new_v4().to_string(),
            name: "webdav_mount".to_string(),
            enabled: false,
            description: Some("Mount remote storage as local drive via WebDAV".to_string()),
        },
        FeatureFlag {
            id: Uuid::new_v4().to_string(),
            name: "real_time_sync".to_string(),
            enabled: true,
            description: Some("Real-time file synchronization across devices".to_string()),
        },
        FeatureFlag {
            id: Uuid::new_v4().to_string(),
            name: "version_history".to_string(),
            enabled: false,
            description: Some("File version history and rollback capabilities".to_string()),
        },
        FeatureFlag {
            id: Uuid::new_v4().to_string(),
            name: "team_shared_folders".to_string(),
            enabled: true,
            description: Some("Team collaboration with shared folders".to_string()),
        },
    ];

    Ok(Json(features))
}

async fn get_feature_status(
    State(_db): State<DatabasePool>,
    path: axum::extract::Path<String>,
) -> Result<Json<FeatureFlag>, ApiError> {
    let feature_name = path.0;

    let is_enabled = match feature_name.as_str() {
        "webdav_mount" | "version_history" => false,
        _ => true,
    };

    Ok(Json(FeatureFlag {
        id: Uuid::new_v4().to_string(),
        name: feature_name,
        enabled: is_enabled,
        description: Some("Feature status".to_string()),
    }))
}

async fn get_capabilities(State(_db): State<DatabasePool>) -> Result<Json<FeatureCapabilities>, ApiError> {
    Ok(Json(FeatureCapabilities {
        features: vec![
            "cloud_transfer".to_string(),
            "local_to_cloud".to_string(),
            "real_time_sync".to_string(),
            "team_shared_folders".to_string(),
        ],
        max_transfer_size_bytes: 10737418240, // 10 GB
        sync_enabled: true,
        backup_enabled: false,
        webdav_support: false,
        multi_provider_sync: true,
    }))
}

async fn enable_feature(
    State(db): State<DatabasePool>,
    Json(req): Json<EnableFeatureRequest>,
) -> Result<Json<FeatureFlag>, ApiError> {
    
    
    let valid_features = [
        "webdav_mount",
        "version_history",
        "advanced_encryption",
    ];

    if !valid_features.contains(&req.feature_name.as_str()) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_feature",
            &format!("Valid features: {}", valid_features.join(", ")),
        ));
    }

    let is_enabled = true;

    sqlx::query("INSERT INTO feature_flags (feature_name, enabled, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (feature_name) DO UPDATE SET enabled = $2, updated_at = NOW()")
        .bind(&req.feature_name)
        .bind(is_enabled)
        .execute(db.pool())
        .await
        .unwrap_or_default();

    Ok(Json(FeatureFlag {
        id: Uuid::new_v4().to_string(),
        name: req.feature_name,
        enabled: is_enabled,
        description: Some("Feature enabled".to_string()),
    }))
}

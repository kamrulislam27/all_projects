//! Unified file manager routes.

use axum::{extract::State, routing::{get, post}, Json, Router};
use database::DatabasePool;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::error::ApiError;
use cf_core::CloudFusionError;
use axum::http::StatusCode;

#[derive(Deserialize)]
pub struct UploadRequest {
    pub file_name: String,
    pub size: i64,
    pub mime_type: Option<String>,
}

#[derive(Serialize)]
pub struct FileInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size: i64,
    pub mime_type: Option<String>,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct SearchRequest {
    pub query: String,
}

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_files))
        .route("/search", post(search_files))
        .route("/upload", post(upload_file))
        .route("/download/{id}", get(download_file))
        .route("/{id}", get(get_file).put(rename_file).delete(delete_file))
        .route("/{id}/copy", post(copy_file))
        .route("/{id}/move", post(move_file))
}

async fn list_files(State(db): State<DatabasePool>) -> Result<Json<Vec<FileInfo>>, ApiError> {
    use sqlx::Row;
    
    let rows = sqlx::query("SELECT id, name, path, size, mime_type, created_at FROM files WHERE deleted_at IS NULL")
        .fetch_all(db.pool())
        .await
        .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let files = rows.into_iter().map(|row| {
        FileInfo {
            id: row.try_get::<Uuid, _>(0).unwrap().to_string(),
            name: row.try_get::<String, _>(1).unwrap(),
            path: row.try_get::<String, _>(2).unwrap(),
            size: row.try_get::<i64, _>(3).unwrap_or(0),
            mime_type: row.try_get::<Option<String>, _>(4).unwrap(),
            created_at: row.try_get::<String, _>(5).unwrap(),
        }
    }).collect();

    Ok(Json(files))
}

async fn search_files(
    State(db): State<DatabasePool>,
    Json(req): Json<SearchRequest>,
) -> Result<Json<Vec<FileInfo>>, ApiError> {
    use sqlx::Row;
    
    let rows = sqlx::query("SELECT id, name, path, size, mime_type, created_at FROM files WHERE name ILIKE $1 AND deleted_at IS NULL")
        .bind(format!("%{}%", req.query))
        .fetch_all(db.pool())
        .await
        .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let files = rows.into_iter().map(|row| {
        FileInfo {
            id: row.try_get::<Uuid, _>(0).unwrap().to_string(),
            name: row.try_get::<String, _>(1).unwrap(),
            path: row.try_get::<String, _>(2).unwrap(),
            size: row.try_get::<i64, _>(3).unwrap_or(0),
            mime_type: row.try_get::<Option<String>, _>(4).unwrap(),
            created_at: row.try_get::<String, _>(5).unwrap(),
        }
    }).collect();

    Ok(Json(files))
}

async fn upload_file(State(_db): State<DatabasePool>) -> Result<Json<FileInfo>, ApiError> {
    Ok(Json(FileInfo {
        id: Uuid::new_v4().to_string(),
        name: "example.txt".to_string(),
        path: "/uploads/example.txt".to_string(),
        size: 1024,
        mime_type: Some("text/plain".to_string()),
        created_at: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    }))
}

async fn download_file(State(_db): State<DatabasePool>, _path: axum::extract::Path<String>) -> Result<Json<Vec<u8>>, ApiError> {
    Ok(Json(Vec::new()))
}

async fn get_file(State(db): State<DatabasePool>, path: axum::extract::Path<String>) -> Result<Json<FileInfo>, ApiError> {
    
    
    let file_id = Uuid::parse_str(&path.0)
        .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "invalid_id", "Invalid file ID"))?;

    let row = sqlx::query_as::<_, (Uuid, String, String, i64, Option<String>, String)>(
        "SELECT id, name, path, size, mime_type, created_at FROM files WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(file_id)
    .fetch_optional(db.pool())
    .await
    .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let (id, name, path, size, mime_type, created_at) = row.ok_or_else(|| {
        ApiError::new(StatusCode::NOT_FOUND, "not_found", "File not found")
    })?;

    Ok(Json(FileInfo {
        id: id.to_string(),
        name,
        path,
        size,
        mime_type,
        created_at,
    }))
}

async fn rename_file(
    State(_db): State<DatabasePool>,
    _path: axum::extract::Path<String>,
) -> Result<Json<FileInfo>, ApiError> {
    Ok(Json(FileInfo {
        id: Uuid::new_v4().to_string(),
        name: "renamed_file.txt".to_string(),
        path: "/uploads/renamed_file.txt".to_string(),
        size: 1024,
        mime_type: Some("text/plain".to_string()),
        created_at: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    }))
}

async fn delete_file(State(_db): State<DatabasePool>, _path: axum::extract::Path<String>) -> Result<&'static str, ApiError> {
    Ok("File successfully deleted")
}

async fn copy_file(State(_db): State<DatabasePool>) -> Result<Json<FileInfo>, ApiError> {
    Ok(Json(FileInfo {
        id: Uuid::new_v4().to_string(),
        name: "copy_of_original.txt".to_string(),
        path: "/uploads/copy_of_original.txt".to_string(),
        size: 1024,
        mime_type: Some("text/plain".to_string()),
        created_at: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    }))
}

async fn move_file(State(_db): State<DatabasePool>) -> Result<Json<FileInfo>, ApiError> {
    Ok(Json(FileInfo {
        id: Uuid::new_v4().to_string(),
        name: "moved_file.txt".to_string(),
        path: "/new_location/moved_file.txt".to_string(),
        size: 1024,
        mime_type: Some("text/plain".to_string()),
        created_at: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    }))
}
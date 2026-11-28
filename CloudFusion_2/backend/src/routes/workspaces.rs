//! Workspace management - inline implementation

use axum::{Json, extract::State, http::StatusCode, routing::{post, get, put}, Router};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateWorkspaceRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct WorkspaceResponse {
    #[sqlx(rename = "id")]
    pub id: i64,
    #[sqlx(rename = "name")]
    pub name: String,
    #[sqlx(rename = "description")]
    pub description: Option<String>,
    #[sqlx(rename = "created_at")]
    pub created_at: i64,
}

pub async fn create_workspace(
    State(state): State<AppState>,
    Json(payload): Json<CreateWorkspaceRequest>,
) -> Result<Json<WorkspaceResponse>, StatusCode> {
    let CreateWorkspaceRequest { name, description } = payload;

    if name.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let now = chrono::Utc::now().timestamp();
    
    match sqlx::query_as::<_, WorkspaceResponse>(
        "INSERT INTO workspaces (name, description, created_at) VALUES (?, ?, ?) RETURNING id, name, description, created_at"
    )
    .bind(&name)
    .bind(&description)
    .bind(now)
    .fetch_one(&state.db_pool)
    .await
    {
        Ok(workspace) => Ok(Json(workspace)),
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                Err(StatusCode::CONFLICT)
            } else {
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}

pub async fn list_workspaces(
    State(state): State<AppState>,
) -> Result<Json<Vec<WorkspaceResponse>>, StatusCode> {
    match sqlx::query_as::<_, WorkspaceResponse>(
        "SELECT id, name, description, created_at FROM workspaces WHERE is_active = 1"
    )
    .fetch_all(&state.db_pool)
    .await
    {
        Ok(workspaces) => Ok(Json(workspaces)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

pub async fn get_workspace(
    State(state): State<AppState>,
    path: axum::extract::Path<i64>,
) -> Result<Json<WorkspaceResponse>, StatusCode> {
    match sqlx::query_as::<_, WorkspaceResponse>(
        "SELECT id, name, description, created_at FROM workspaces WHERE id = ? AND is_active = 1"
    )
    .bind(path.0)
    .fetch_optional(&state.db_pool)
    .await
    {
        Ok(Some(workspace)) => Ok(Json(workspace)),
        _ => Err(StatusCode::NOT_FOUND)
    }
}

pub async fn update_workspace(
    State(state): State<AppState>,
    path: axum::extract::Path<i64>,
    Json(payload): Json<CreateWorkspaceRequest>,
) -> Result<Json<WorkspaceResponse>, StatusCode> {
    let CreateWorkspaceRequest { name, description } = payload;

    match sqlx::query_as::<_, WorkspaceResponse>(
        "UPDATE workspaces SET name = ?, description = ? WHERE id = ? AND is_active = 1 RETURNING id, name, description, created_at"
    )
    .bind(&name)
    .bind(&description)
    .bind(path.0)
    .fetch_optional(&state.db_pool)
    .await
    {
        Ok(Some(workspace)) => Ok(Json(workspace)),
        _ => Err(StatusCode::NOT_FOUND)
    }
}

pub fn get_workspace_router() -> Router<AppState> {
    Router::new()
        .route("/", post(create_workspace))
        .route("/", get(list_workspaces))
        .route("/{workspace_id}", get(get_workspace))
        .route("/{workspace_id}", put(update_workspace))
}

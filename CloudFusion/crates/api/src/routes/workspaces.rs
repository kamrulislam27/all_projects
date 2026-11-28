//! Workspace routes.

use axum::{routing::get, Router};
use serde::{Deserialize, Serialize};
use database::DatabasePool;

#[derive(Deserialize)]
pub struct CreateWorkspaceRequest {
    pub name: String,
}

#[derive(Serialize)]
pub struct WorkspaceResponse {
    pub id: String,
    pub name: String,
    pub role: String,
}

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_workspaces).post(create_workspace))
        .route("/{id}", get(get_workspace))
}

async fn list_workspaces() -> &'static str {
    "[]"
}

async fn create_workspace() -> &'static str {
    "{}"
}

async fn get_workspace() -> &'static str {
    "{}"
}
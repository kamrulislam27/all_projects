//! Authentication routes.

use axum::{extract::State, routing::{post, get}, Json, Router, http::HeaderMap};
use serde::{Deserialize, Serialize};
use database::DatabasePool;
use auth::{hash_password, verify_password, create_jwt, validate_jwt};
use crate::error::ApiError;
use uuid::Uuid;
use axum::http::StatusCode;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: String,
}

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
}

async fn register(
    State(db): State<DatabasePool>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    if req.email.is_empty() || req.password.is_empty() {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "validation", "Email and password required"));
    }

    let password_hash = hash_password(&req.password)?;

    let row = sqlx::query_as::<_, (Uuid,)>(
        "INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id"
    )
    .bind(&req.email)
    .bind(&password_hash)
    .fetch_one(db.pool())
    .await
    .map_err(|e| {
        if e.to_string().contains("duplicate key") {
            ApiError::new(StatusCode::CONFLICT, "conflict", "Email already registered")
        } else {
            ApiError::from(cf_core::CloudFusionError::Database(e.to_string()))
        }
    })?;

    let user_id = row.0.to_string();
    let token = create_jwt(&user_id)?;

    // Also automatically create a personal workspace for the new user
    let _ = sqlx::query(
        "INSERT INTO workspaces (name, owner_id) VALUES ($1, $2)"
    )
    .bind(format!("{}'s Personal Workspace", req.email))
    .bind(row.0)
    .execute(db.pool())
    .await;

    Ok(Json(AuthResponse { token, user_id }))
}

async fn login(
    State(db): State<DatabasePool>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let row = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, password_hash FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(db.pool())
    .await
    .map_err(|e| ApiError::from(cf_core::CloudFusionError::Database(e.to_string())))?;

    let (user_id_uuid, password_hash) = match row {
        Some(r) => r,
        None => return Err(ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized", "Invalid email or password")),
    };

    let valid = verify_password(&req.password, &password_hash)?;
    if !valid {
        return Err(ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized", "Invalid email or password"));
    }

    let user_id = user_id_uuid.to_string();
    let token = create_jwt(&user_id)?;

    Ok(Json(AuthResponse { token, user_id }))
}

async fn logout() -> &'static str {
    "ok"
}

async fn me(
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let auth_header = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized", "Missing Authorization header"))?;

    let token = auth_header.strip_prefix("Bearer ")
        .ok_or(ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized", "Invalid token format"))?;

    let claims = validate_jwt(token)?;

    Ok(Json(serde_json::json!({
        "user_id": claims.sub,
    })))
}
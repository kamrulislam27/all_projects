//! User management - inline implementation

use axum::{Json, extract::State, http::StatusCode, routing::post, Router};
use serde::{Deserialize, Serialize};
use bcrypt::{hash, verify, DEFAULT_COST};
use sqlx::FromRow;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub id: i64,
    pub email: String,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub user: UserResponse,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserResponse {
    #[sqlx(rename = "id")]
    pub id: i64,
    #[sqlx(rename = "email")]
    pub email: String,
    #[sqlx(rename = "created_at")]
    pub created_at: i64,
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, StatusCode> {
    let RegisterRequest { email, password } = payload;

    if email.trim().is_empty() || password.len() < 8 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let password_hash = match hash(&password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let now = chrono::Utc::now().timestamp();
    
    match sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (email, password_hash, is_active, created_at) VALUES (?, ?, 1, ?)"
    )
    .bind(&email)
    .bind(&password_hash)
    .bind(now)
    .fetch_one(&state.db_pool)
    .await
    {
        Ok(user_id) => Ok(Json(RegisterResponse { id: user_id, email, created_at: now })),
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                Err(StatusCode::CONFLICT)
            } else {
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    let LoginRequest { email, password } = payload;

    match sqlx::query_as::<_, (i64, String, i64)>(
        "SELECT id, email, created_at FROM users WHERE email = ? AND is_active = 1"
    )
    .bind(&email)
    .fetch_optional(&state.db_pool)
    .await
    {
        Ok(Some((user_id, stored_email, created_at))) => {
            match sqlx::query_scalar::<_, String>(
                "SELECT password_hash FROM users WHERE id = ?"
            )
            .bind(user_id)
            .fetch_one(&state.db_pool)
            .await
            {
                Ok(password_hash) if verify(&password, &password_hash).unwrap_or(false) => {
                    let access_token = format!("cloudfusion_{}_{}", user_id, chrono::Utc::now().timestamp());
                    
                    sqlx::query("UPDATE users SET last_login_at = ? WHERE id = ?")
                        .bind(chrono::Utc::now().timestamp())
                        .bind(user_id)
                        .execute(&state.db_pool)
                        .await
                        .ok();

                    Ok(Json(LoginResponse {
                        access_token,
                        user: UserResponse { id: user_id, email: stored_email, created_at },
                    }))
                }
                _ => Err(StatusCode::UNAUTHORIZED)
            }
        }
        _ => Err(StatusCode::UNAUTHORIZED)
    }
}

pub fn get_user_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

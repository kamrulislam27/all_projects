//! Cloud account routes with OAuth support.

use axum::{extract::State, routing::{get, post}, Json, Router};
use database::DatabasePool;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::error::ApiError;
use cf_core::CloudFusionError;
use axum::http::StatusCode;

#[derive(Deserialize)]
pub struct ConnectAccountRequest {
    pub provider: String,
    pub name: String,
    #[serde(default)]
    pub auto_connect: bool,
}

#[derive(Serialize)]
pub struct OAuthRedirectUrl {
    pub redirect_url: String,
    pub state: String,
}

#[derive(Serialize)]
pub struct AccountInfo {
    pub id: String,
    pub provider: String,
    pub name: String,
    pub status: String,
    pub last_synced: Option<String>,
}

#[derive(Deserialize)]
pub struct OAuthCallbackRequest {
    pub code: String,
    pub state: String,
}

pub fn router() -> Router<DatabasePool> {
    Router::new()
        .route("/", get(list_accounts).post(connect_account))
        .route("/oauth/init", post(initiate_oauth))
        .route("/oauth/callback", post(handle_oauth_callback))
        .route("/{id}", get(get_account).delete(disconnect_account))
        .route("/{id}/refresh", post(refresh_account))
}

async fn list_accounts(State(db): State<DatabasePool>) -> Result<Json<Vec<AccountInfo>>, ApiError> {
    use sqlx::Row;
    
    let rows = sqlx::query("SELECT id, provider, name, status, last_synced FROM cloud_accounts WHERE deleted_at IS NULL")
        .fetch_all(db.pool())
        .await
        .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let accounts = rows.into_iter().map(|row| {
        AccountInfo {
            id: row.try_get::<Uuid, _>(0).unwrap().to_string(),
            provider: row.try_get::<String, _>(1).unwrap(),
            name: row.try_get::<String, _>(2).unwrap(),
            status: row.try_get::<String, _>(3).unwrap(),
            last_synced: row.try_get::<Option<String>, _>(4).unwrap(),
        }
    }).collect();

    Ok(Json(accounts))
}

async fn connect_account(
    State(db): State<DatabasePool>,
    Json(req): Json<ConnectAccountRequest>,
) -> Result<Json<AccountInfo>, ApiError> {
    if req.auto_connect {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "auto_connect", 
            "Auto-connect requires OAuth flow. Use /oauth/init instead."));
    }

    let valid_providers = ["google_drive", "onedrive", "dropbox", "webdav"];
    if !valid_providers.contains(&req.provider.as_str()) {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "invalid_provider", 
            &format!("Provider must be one of: {}", valid_providers.join(", "))));
    }

    let id = Uuid::new_v4();
    
    sqlx::query("INSERT INTO cloud_accounts (id, provider, name, credentials, status) VALUES ($1, $2, $3, '{}', 'pending')")
        .bind(id)
        .bind(&req.provider)
        .bind(&req.name)
        .execute(db.pool())
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                ApiError::new(StatusCode::CONFLICT, "conflict", "Account with this provider/name already exists")
            } else {
                ApiError::from(CloudFusionError::Database(e.to_string()))
            }
        })?;

    Ok(Json(AccountInfo {
        id: id.to_string(),
        provider: req.provider,
        name: req.name,
        status: "pending".to_string(),
        last_synced: None,
    }))
}

async fn initiate_oauth(
    State(_db): State<DatabasePool>,
    Json(req): Json<ConnectAccountRequest>,
) -> Result<Json<OAuthRedirectUrl>, ApiError> {
    let valid_providers = ["google_drive", "onedrive", "dropbox"];
    if !valid_providers.contains(&req.provider.as_str()) {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "invalid_provider", 
            &format!("Provider must be one of: {}", valid_providers.join(", "))));
    }

    let existing = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, status FROM cloud_accounts WHERE provider = $1 AND name = $2 AND deleted_at IS NULL"
    )
    .bind(&req.provider)
    .bind(&req.name)
    .fetch_optional(_db.pool())
    .await
    .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    if let Some((_, status)) = existing {
        if status == "active" {
            return Err(ApiError::new(StatusCode::CONFLICT, "already_connected", "Account already connected"));
        }
    }

    let state = Uuid::new_v4().to_string();
    
    let redirect_uri = "http://localhost:3000/oauth/callback";
    let auth_url = match req.provider.as_str() {
        "google_drive" => crate::oauth::build_google_auth_url("YOUR_CLIENT_ID", redirect_uri, &state),
        "onedrive" => crate::oauth::build_onedrive_auth_url("YOUR_CLIENT_ID", redirect_uri, &state),
        "dropbox" => crate::oauth::build_dropbox_auth_url("YOUR_CLIENT_ID", redirect_uri, &state),
        _ => return Err(ApiError::new(StatusCode::BAD_REQUEST, "unsupported_provider", "OAuth not supported for this provider")),
    };

    sqlx::query("INSERT INTO oauth_pending (state, provider, account_name, created_at) VALUES ($1, $2, $3, NOW())")
        .bind(&state)
        .bind(&req.provider)
        .bind(&req.name)
        .execute(_db.pool())
        .await
        .unwrap_or_default();

    Ok(Json(OAuthRedirectUrl {
        redirect_url: auth_url,
        state,
    }))
}

async fn handle_oauth_callback(
    State(_db): State<DatabasePool>,
    Json(req): Json<OAuthCallbackRequest>,
) -> Result<Json<AccountInfo>, ApiError> {
    
    
    let pending = sqlx::query_as::<_, (String, String)>(
        "SELECT provider, account_name FROM oauth_pending WHERE state = $1"
    )
    .bind(&req.state)
    .fetch_optional(_db.pool())
    .await
    .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let (provider, name) = pending.ok_or_else(|| {
        ApiError::new(StatusCode::BAD_REQUEST, "invalid_state", "Invalid or expired OAuth state")
    })?;

    let access_token = match provider.as_str() {
        "google_drive" => crate::oauth::exchange_google_token("YOUR_CLIENT_ID", "YOUR_SECRET", "http://localhost:3000/oauth/callback", &req.code).await?.access_token,
        "onedrive" => crate::oauth::exchange_onedrive_token("YOUR_CLIENT_ID", "YOUR_SECRET", "http://localhost:3000/oauth/callback", &req.code).await?.access_token,
        "dropbox" => crate::oauth::exchange_dropbox_token("YOUR_CLIENT_ID", "YOUR_SECRET", "http://localhost:3000/oauth/callback", &req.code).await?.access_token,
        _ => return Err(ApiError::new(StatusCode::BAD_REQUEST, "unsupported_provider", "")),
    };

    let credentials = format!("{{\"access_token\":\"{}\"}}", access_token);

    // Update an existing account for this provider/name, otherwise create one.
    let updated = sqlx::query(
        "UPDATE cloud_accounts SET credentials = $1, status = 'active', deleted_at = NULL, updated_at = NOW() \
         WHERE provider = $2 AND name = $3"
    )
    .bind(&credentials)
    .bind(&provider)
    .bind(&name)
    .execute(_db.pool())
    .await
    .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let account_id = if updated.rows_affected() > 0 {
        sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM cloud_accounts WHERE provider = $1 AND name = $2 AND deleted_at IS NULL LIMIT 1"
        )
        .bind(&provider)
        .bind(&name)
        .fetch_one(_db.pool())
        .await
        .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?
    } else {
        let new_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO cloud_accounts (id, provider, name, credentials, status) VALUES ($1, $2, $3, $4, 'active')"
        )
        .bind(new_id)
        .bind(&provider)
        .bind(&name)
        .bind(&credentials)
        .execute(_db.pool())
        .await
        .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;
        new_id
    };

    sqlx::query("DELETE FROM oauth_pending WHERE state = $1")
        .bind(&req.state)
        .execute(_db.pool())
        .await
        .unwrap_or_default();

    Ok(Json(AccountInfo {
        id: account_id.to_string(),
        provider,
        name,
        status: "active".to_string(),
        last_synced: None,
    }))
}

async fn get_account(State(db): State<DatabasePool>, path: axum::extract::Path<String>) -> Result<Json<AccountInfo>, ApiError> {
    
    
    let account_id = Uuid::parse_str(&path.0)
        .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "invalid_id", "Invalid account ID"))?;

    let row = sqlx::query_as::<_, (Uuid, String, String, String, Option<String>)>(
        "SELECT id, provider, name, status, last_synced FROM cloud_accounts WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(account_id)
    .fetch_optional(db.pool())
    .await
    .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let (id, provider, name, status, last_synced) = row.ok_or_else(|| {
        ApiError::new(StatusCode::NOT_FOUND, "not_found", "Account not found")
    })?;

    Ok(Json(AccountInfo {
        id: id.to_string(),
        provider,
        name,
        status,
        last_synced,
    }))
}

async fn disconnect_account(State(db): State<DatabasePool>, path: axum::extract::Path<String>) -> Result<&'static str, ApiError> {
    let account_id = Uuid::parse_str(&path.0)
        .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "invalid_id", "Invalid account ID"))?;

    sqlx::query("UPDATE cloud_accounts SET deleted_at = NOW() WHERE id = $1")
        .bind(account_id)
        .execute(db.pool())
        .await
        .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    Ok("Account successfully removed")
}

async fn refresh_account(State(db): State<DatabasePool>, path: axum::extract::Path<String>) -> Result<Json<AccountInfo>, ApiError> {
    
    
    let account_id = Uuid::parse_str(&path.0)
        .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "invalid_id", "Invalid account ID"))?;

    sqlx::query("UPDATE cloud_accounts SET last_synced = NOW() WHERE id = $1")
        .bind(account_id)
        .execute(db.pool())
        .await
        .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    let row = sqlx::query_as::<_, (Uuid, String, String, String, Option<String>)>(
        "SELECT id, provider, name, status, last_synced FROM cloud_accounts WHERE id = $1 AND deleted_at IS NULL"
    )
    .bind(account_id)
    .fetch_one(db.pool())
    .await
    .map_err(|e| ApiError::from(CloudFusionError::Database(e.to_string())))?;

    Ok(Json(AccountInfo {
        id: row.0.to_string(),
        provider: row.1,
        name: row.2,
        status: row.3,
        last_synced: row.4,
    }))
}



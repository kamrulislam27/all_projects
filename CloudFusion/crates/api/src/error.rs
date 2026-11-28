//! Consistent API error responses.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use cf_core::CloudFusionError;
use crate::oauth::OAuthError;

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub error: String,
    pub message: String,
}

pub struct ApiError {
    pub status: StatusCode,
    pub error: &'static str,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, error: &'static str, message: impl Into<String>) -> Self {
        Self { status, error, message: message.into() }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            error: self.error.to_string(),
            message: self.message,
        };
        (self.status, Json(body)).into_response()
    }
}

impl From<CloudFusionError> for ApiError {
    fn from(err: CloudFusionError) -> Self {
        match err {
            CloudFusionError::NotFound(m) => ApiError::new(StatusCode::NOT_FOUND, "not_found", m),
            CloudFusionError::Unauthorized => {
                ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized", "Authentication required")
            }
            CloudFusionError::Forbidden(m) => ApiError::new(StatusCode::FORBIDDEN, "forbidden", m),
            CloudFusionError::Validation(m) => {
                ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "validation", m)
            }
            CloudFusionError::Conflict(m) => ApiError::new(StatusCode::CONFLICT, "conflict", m),
            CloudFusionError::Database(m) => {
                ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "database", m)
            }
            CloudFusionError::Provider(m) => {
                ApiError::new(StatusCode::BAD_GATEWAY, "provider", m)
            }
            CloudFusionError::Internal(m) => {
                ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", m)
            }
        }
    }
}

impl From<OAuthError> for ApiError {
    fn from(err: OAuthError) -> Self {
        match err {
            OAuthError::TokenExchange(m) => ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "token_exchange", m),
            OAuthError::InvalidTokenResponse => ApiError::new(StatusCode::BAD_GATEWAY, "invalid_token", "Invalid token response"),
            OAuthError::UnsupportedProvider(p) => ApiError::new(StatusCode::BAD_REQUEST, "unsupported_provider", p),
            OAuthError::ApiError { status, message } => ApiError::new(StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), "provider_error", message),
        }
    }
}

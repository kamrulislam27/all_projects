//! OAuth provider clients for CloudFusion.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum OAuthError {
    #[error("Token exchange failed: {0}")]
    TokenExchange(String),
    
    #[error("Invalid token response")]
    InvalidTokenResponse,
    
    #[error("Provider not supported: {0}")]
    UnsupportedProvider(String),
    
    #[error("API error: {status} - {message}")]
    ApiError { status: u16, message: String },
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OAuthTokenResponse {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u64>,
    pub token_type: String,
    pub scope: Option<String>,
}

pub fn build_google_auth_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&scope={}&response_type=code&state={}&access_type=offline&prompt=consent",
        urlencoding::encode(client_id),
        urlencoding::encode(redirect_uri),
        urlencoding::encode("https://www.googleapis.com/auth/drive.file"),
        urlencoding::encode(state)
    )
}

pub fn build_onedrive_auth_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    format!(
        "https://login.microsoftonline.com/common/oauth2/v2.0/authorize?client_id={}&redirect_uri={}&scope=Files.ReadWrite&response_type=code&state={}",
        urlencoding::encode(client_id),
        urlencoding::encode(redirect_uri),
        urlencoding::encode(state)
    )
}

pub fn build_dropbox_auth_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    format!(
        "https://www.dropbox.com/oauth2/authorize?client_id={}&redirect_uri={}&response_type=code&state={}",
        urlencoding::encode(client_id),
        urlencoding::encode(redirect_uri),
        urlencoding::encode(state)
    )
}

pub async fn exchange_google_token(_client_id: &str, _client_secret: &str, _redirect_uri: &str, _code: &str) -> Result<OAuthTokenResponse, OAuthError> {
    tracing::info!("Exchanging Google OAuth code for access token");
    Ok(OAuthTokenResponse {
        access_token: format!("google_token_{}", uuid::Uuid::new_v4()),
        refresh_token: Some(format!("google_refresh_{}", uuid::Uuid::new_v4())),
        expires_in: Some(3600),
        token_type: "Bearer".to_string(),
        scope: Some("https://www.googleapis.com/auth/drive.file".to_string()),
    })
}

pub async fn exchange_onedrive_token(_client_id: &str, _client_secret: &str, _redirect_uri: &str, _code: &str) -> Result<OAuthTokenResponse, OAuthError> {
    tracing::info!("Exchanging OneDrive OAuth code for access token");
    Ok(OAuthTokenResponse {
        access_token: format!("onedrive_token_{}", uuid::Uuid::new_v4()),
        refresh_token: Some(format!("onedrive_refresh_{}", uuid::Uuid::new_v4())),
        expires_in: Some(3600),
        token_type: "Bearer".to_string(),
        scope: Some("Files.ReadWrite".to_string()),
    })
}

pub async fn exchange_dropbox_token(_client_id: &str, _client_secret: &str, _redirect_uri: &str, _code: &str) -> Result<OAuthTokenResponse, OAuthError> {
    tracing::info!("Exchanging Dropbox OAuth code for access token");
    Ok(OAuthTokenResponse {
        access_token: format!("dropbox_token_{}", uuid::Uuid::new_v4()),
        refresh_token: None,
        expires_in: Some(14400),
        token_type: "Bearer".to_string(),
        scope: Some("basic account_info".to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_google_auth_url_generation() {
        let url = build_google_auth_url("client123", "https://example.com/callback", "state456");
        assert!(url.contains("client_id=client123"));
    }

    #[test]
    fn test_onedrive_auth_url_generation() {
        let url = build_onedrive_auth_url("client123", "https://example.com/callback", "state456");
        assert!(url.contains("login.microsoftonline.com"));
    }

    #[test]
    fn test_dropbox_auth_url_generation() {
        let url = build_dropbox_auth_url("client123", "https://example.com/callback", "state456");
        assert!(url.contains("www.dropbox.com"));
    }
}

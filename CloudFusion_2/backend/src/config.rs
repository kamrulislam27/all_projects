//! Application configuration and environment variable loading

use std::env;

/// Application configuration loaded from environment variables
#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub env: String,
    pub jwt_secret: String,
    pub port: u16,
}

impl Config {
    /// Load configuration from environment variables
    pub fn load() -> Result<Self, ConfigError> {
        // Try to load .env file (optional)
        #[cfg(feature = "dotenv")]
        dotenv::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| ConfigError::MissingEnvVar("DATABASE_URL".to_string()))?;

        let jwt_secret = env::var("CLOUDFUSION_JWT_SECRET")
            .unwrap_or_else(|_| "dev-jwt-secret-change-in-production".to_string());

        let env = env::var("CLOUDFUSION_ENV").unwrap_or_else(|_| "development".to_string());

        let port: u16 = env::var("PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3000);

        Ok(Self {
            database_url,
            env,
            jwt_secret,
            port,
        })
    }
}

#[derive(Debug)]
pub enum ConfigError {
    MissingEnvVar(String),
    InvalidValue(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::MissingEnvVar(var) => write!(f, "Missing required env var: {}", var),
            ConfigError::InvalidValue(var) => write!(f, "Invalid value for: {}", var),
        }
    }
}

impl std::error::Error for ConfigError {}

//! Token Manager Service - Handles OAuth token storage operations

use sqlx::{Pool, Sqlite};

/// OAuth token storage operations (simplified version)
pub struct TokenManager {
    db_pool: Pool<Sqlite>,
}

impl TokenManager {
    pub fn new(db_pool: Pool<Sqlite>) -> Self {
        TokenManager { db_pool }
    }

    /// Store new OAuth token for user/provider combination
    pub async fn store_token(
        &self,
        user_id: i64,
        provider: &str,
        access_token: &str,
        refresh_token: Option<&str>,
        expires_at: chrono::DateTime<chrono::Utc>,
        scope: &str,
    ) -> Result<(), sqlx::Error> {
        let expires_str = expires_to_string(&expires_at);
        
        match refresh_token {
            Some(refresh) => {
                sqlx::query(
                    r#"
                    INSERT INTO oauth_tokens (user_id, provider, access_token, refresh_token, expires_at, scope)
                    VALUES (?, ?, ?, ?, ?, ?)
                    ON CONFLICT(user_id, provider) DO UPDATE SET
                        access_token = excluded.access_token,
                        refresh_token = excluded.refresh_token,
                        expires_at = excluded.expires_at,
                        scope = excluded.scope,
                        updated_at = CURRENT_TIMESTAMP
                    "#
                )
                .bind(user_id)
                .bind(provider)
                .bind(access_token)
                .bind(refresh)
                .bind(&expires_str)
                .bind(scope)
                .execute(&self.db_pool)
                .await?;
            }
            None => {
                sqlx::query(
                    r#"
                    INSERT INTO oauth_tokens (user_id, provider, access_token, refresh_token, expires_at, scope)
                    VALUES (?, ?, ?, NULL, ?, ?)
                    ON CONFLICT(user_id, provider) DO UPDATE SET
                        access_token = excluded.access_token,
                        expires_at = excluded.expires_at,
                        scope = excluded.scope,
                        updated_at = CURRENT_TIMESTAMP
                    "#
                )
                .bind(user_id)
                .bind(provider)
                .bind(access_token)
                .bind(&expires_str)
                .bind(scope)
                .execute(&self.db_pool)
                .await?;
            }
        }

        Ok(())
    }

    /// Retrieve stored access token for user/provider
    pub async fn get_access_token(&self, user_id: i64, provider: &str) -> Result<Option<String>, sqlx::Error> {
        let token = sqlx::query_scalar::<_, String>(
            "SELECT access_token FROM oauth_tokens WHERE user_id = ? AND provider = ?"
        )
        .bind(user_id)
        .bind(provider)
        .fetch_optional(&self.db_pool)
        .await?;

        Ok(token)
    }

    /// Check if token needs refresh (expires within 5 minutes)
    pub async fn needs_refresh(&self, user_id: i64, provider: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT CAST((julianday('now') - julianday(expires_at)) * 86400 AS INTEGER) 
            FROM oauth_tokens 
            WHERE user_id = ? AND provider = ?
            "#
        )
        .bind(user_id)
        .bind(provider)
        .fetch_optional(&self.db_pool)
        .await?;

        Ok(result.map(|seconds_left| seconds_left < 300).unwrap_or(false))
    }

    /// Get refresh token for user/provider (if exists)
    pub async fn get_refresh_token(&self, user_id: i64, provider: &str) -> Result<Option<String>, sqlx::Error> {
        let token = sqlx::query_scalar::<_, String>(
            "SELECT refresh_token FROM oauth_tokens WHERE user_id = ? AND provider = ?"
        )
        .bind(user_id)
        .bind(provider)
        .fetch_optional(&self.db_pool)
        .await?;

        Ok(token)
    }

    /// Disconnect user from provider (delete tokens)
    pub async fn disconnect_provider(&self, user_id: i64, provider: &str) -> Result<u64, sqlx::Error> {
        let result = sqlx::query("DELETE FROM oauth_tokens WHERE user_id = ? AND provider = ?")
            .bind(user_id)
            .bind(provider)
            .execute(&self.db_pool)
            .await?;

        Ok(result.rows_affected())
    }

    /// Verify provider is connected (has valid token)
    pub async fn is_connected(&self, user_id: i64, provider: &str) -> Result<bool, sqlx::Error> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM oauth_tokens WHERE user_id = ? AND provider = ?"
        )
        .bind(user_id)
        .bind(provider)
        .fetch_one(&self.db_pool)
        .await?;

        Ok(count > 0)
    }
}

/// Helper to convert DateTime to string
fn expires_to_string(date: &chrono::DateTime<chrono::Utc>) -> String {
    date.format("%Y-%m-%d %H:%M:%S").to_string()
}

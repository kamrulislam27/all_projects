//! JWT creation and validation.

use chrono::{Utc, Duration};
use jsonwebtoken::{encode, decode, Header, EncodingKey, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use cf_core::CloudFusionError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
}

fn jwt_secret() -> &'static [u8] {
    std::env::var("CLOUDFUSION_JWT_SECRET")
        .unwrap_or_else(|_| "cloudfusion-dev-secret-change-me".to_string())
        .into_bytes()
        .leak()
}

pub fn create_jwt(subject: &str) -> Result<String, CloudFusionError> {
    let now = Utc::now();
    let exp = (now + Duration::hours(24)).timestamp() as usize;
    let claims = Claims {
        sub: subject.to_string(),
        exp,
        iat: now.timestamp() as usize,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(jwt_secret()))
        .map_err(|e| CloudFusionError::Internal(e.to_string()))
}

pub fn validate_jwt(token: &str) -> Result<Claims, CloudFusionError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| CloudFusionError::Unauthorized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jwt_roundtrip() {
        let token = create_jwt("user-123").unwrap();
        let claims = validate_jwt(&token).unwrap();
        assert_eq!(claims.sub, "user-123");
    }

    #[test]
    fn invalid_jwt_rejected() {
        let result = validate_jwt("not.a.valid.token");
        assert!(result.is_err());
    }
}

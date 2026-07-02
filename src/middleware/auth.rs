use axum::{
    async_trait,
    extract::{FromRef, FromRequestParts},
    http::{request::Parts, HeaderMap},
};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    services::auth::{AccessClaims, JwtService},
    AppState,
};

/// Injected into handlers that require authentication.
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub claims: AccessClaims,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthenticatedUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);

        let token = extract_bearer_token(&parts.headers).ok_or_else(|| {
            AppError::Unauthorized("Missing or malformed Authorization header".to_string())
        })?;

        let claims = JwtService::decode_access_token(&token, &app_state.config.jwt)?;

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthorized("Invalid user id in token".to_string()))?;

        Ok(AuthenticatedUser { user_id, claims })
    }
}

/// Extract the raw Bearer token from the Authorization header.
pub fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let auth_header = headers.get("Authorization")?.to_str().ok()?;
    if auth_header.starts_with("Bearer ") {
        Some(auth_header[7..].trim().to_string())
    } else {
        None
    }
}

/// Extract the client IP from X-Forwarded-For or the peer address.
pub fn extract_ip(headers: &HeaderMap) -> Option<String> {
    if let Some(forwarded) = headers.get("x-forwarded-for") {
        if let Ok(val) = forwarded.to_str() {
            return Some(val.split(',').next().unwrap_or(val).trim().to_string());
        }
    }
    None
}

/// Extract User-Agent string.
pub fn extract_user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

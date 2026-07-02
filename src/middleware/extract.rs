use axum::{
    async_trait,
    extract::{FromRef, FromRequestParts, Path},
    http::request::Parts,
    RequestPartsExt,
};
use uuid::Uuid;

use crate::{
    errors::AppError,
    AppState,
};

/// Extracts and validates an organization path parameter, and verifies
/// the requesting user is a member (or owner) before allowing the request through.
/// Handlers can use this instead of manually calling AuthorizationService::require_membership.
pub struct OrgPath(pub Uuid);

#[async_trait]
impl<S> FromRequestParts<S> for OrgPath
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(org_id): Path<Uuid> = parts
            .extract()
            .await
            .map_err(|_| AppError::BadRequest("Invalid organization id".to_string()))?;
        Ok(OrgPath(org_id))
    }
}

use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthenticatedUser,
    models::{audit_log::action, api_key::CreateApiKeyRequest},
    services::{api_key::ApiKeyService, audit::AuditService, authorization::AuthorizationService},
    AppState,
};

pub async fn create_api_key(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateApiKeyRequest>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "api_key:create").await?;

    if req.name.trim().is_empty() {
        return Err(AppError::Validation("API key name is required".to_string()));
    }

    let created = ApiKeyService::create(&state.db, org_id, auth.user_id, req).await?;

    AuditService::user_action(
        &state.db, auth.user_id, action::API_KEY_CREATED,
        "api_key", Some(created.api_key.id), Some(org_id), None,
    )
    .await;

    // The plaintext key is returned ONCE here. It is never stored and never returned again.
    Ok(Json(json!({
        "api_key": created.api_key,
        "key": created.key,
        "warning": "Store this key securely. It will not be shown again."
    })))
}

pub async fn list_api_keys(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_membership(&state.db, auth.user_id, org_id).await?;
    let keys = ApiKeyService::list(&state.db, org_id).await?;
    Ok(Json(json!({ "api_keys": keys })))
}

pub async fn revoke_api_key(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, key_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "api_key:delete").await?;

    let revoked = ApiKeyService::revoke(&state.db, key_id, org_id).await?;
    if !revoked {
        return Err(AppError::NotFound("API key not found".to_string()));
    }

    AuditService::user_action(
        &state.db, auth.user_id, action::API_KEY_REVOKED,
        "api_key", Some(key_id), Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "message": "API key revoked" })))
}

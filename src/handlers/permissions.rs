use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    errors::AppResult,
    middleware::auth::AuthenticatedUser,
    models::{audit_log::action, permission::{CreatePermissionRequest, PermissionCheck}},
    repositories::permission::PermissionRepository,
    services::{audit::AuditService, authorization::AuthorizationService},
    AppState,
};

pub async fn create_permission(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<CreatePermissionRequest>,
) -> AppResult<Json<Value>> {
    // Permission creation is a global admin action (no org scope here)
    let perm = PermissionRepository::create(
        &state.db,
        &req.name,
        req.description.as_deref(),
        &req.resource,
        &req.action,
    )
    .await?;

    AuditService::user_action(
        &state.db, auth.user_id, action::PERMISSION_CREATED,
        "permission", Some(perm.id), None, None,
    )
    .await;

    Ok(Json(json!({ "permission": perm })))
}

pub async fn list_permissions(
    State(state): State<AppState>,
    _auth: AuthenticatedUser,
) -> AppResult<Json<Value>> {
    let perms = PermissionRepository::list(&state.db).await?;
    Ok(Json(json!({ "permissions": perms })))
}

#[derive(Debug, Deserialize)]
pub struct CheckPermissionQuery {
    pub organization_id: Uuid,
    pub permission: String,
}

pub async fn check_permission(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Query(query): Query<CheckPermissionQuery>,
) -> AppResult<Json<Value>> {
    let result = AuthorizationService::check_permission(
        &state.db,
        PermissionCheck {
            user_id: auth.user_id,
            organization_id: query.organization_id,
            permission: query.permission,
        },
    )
    .await?;
    Ok(Json(json!(result)))
}

pub async fn get_user_permissions_in_org(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_membership(&state.db, auth.user_id, org_id).await?;
    let perms = PermissionRepository::get_user_permissions_in_org(&state.db, auth.user_id, org_id).await?;
    Ok(Json(json!({ "permissions": perms })))
}

use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthenticatedUser,
    models::{audit_log::action, role::{AssignPermissionsRequest, CreateRoleRequest, UpdateRoleRequest}},
    repositories::role::RoleRepository,
    services::{audit::AuditService, authorization::AuthorizationService},
    AppState,
};

pub async fn create_role(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateRoleRequest>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "role:create").await?;

    if req.name.trim().is_empty() {
        return Err(AppError::Validation("Role name is required".to_string()));
    }

    let role = RoleRepository::create(&state.db, org_id, &req.name, req.description.as_deref()).await?;

    AuditService::user_action(
        &state.db, auth.user_id, action::ROLE_CREATED,
        "role", Some(role.id), Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "role": role })))
}

pub async fn list_roles(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_membership(&state.db, auth.user_id, org_id).await?;
    let roles = RoleRepository::list_for_org(&state.db, org_id).await?;
    Ok(Json(json!({ "roles": roles })))
}

pub async fn get_role(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, role_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_membership(&state.db, auth.user_id, org_id).await?;
    let role = RoleRepository::find_by_id_with_permissions(&state.db, role_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Role {} not found", role_id)))?;
    Ok(Json(json!({ "role": role })))
}

pub async fn update_role(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, role_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateRoleRequest>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "role:update").await?;

    let role = RoleRepository::update(&state.db, role_id, req.name.as_deref(), None).await?;

    AuditService::user_action(
        &state.db, auth.user_id, action::ROLE_UPDATED,
        "role", Some(role.id), Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "role": role })))
}

pub async fn delete_role(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, role_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "role:delete").await?;

    let deleted = RoleRepository::delete(&state.db, role_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Role not found or is a system role".to_string()));
    }

    AuditService::user_action(
        &state.db, auth.user_id, action::ROLE_DELETED,
        "role", Some(role_id), Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "message": "Role deleted" })))
}

pub async fn assign_permissions_to_role(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, role_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AssignPermissionsRequest>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "role:update").await?;

    // Verify role belongs to org
    let role = RoleRepository::find_by_id(&state.db, role_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Role {} not found", role_id)))?;
    if role.organization_id != org_id {
        return Err(AppError::BadRequest("Role does not belong to this organization".to_string()));
    }

    RoleRepository::assign_permissions(&state.db, role_id, &req.permission_ids).await?;

    AuditService::user_action(
        &state.db, auth.user_id, action::PERMISSION_ASSIGNED,
        "role", Some(role_id), Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "message": "Permissions assigned to role" })))
}

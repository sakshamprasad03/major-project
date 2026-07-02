use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthenticatedUser,
    models::{audit_log::action, membership::{AddMemberRequest, AssignRoleRequest}},
    repositories::{membership::MembershipRepository, role::RoleRepository, user::UserRepository},
    services::{audit::AuditService, authorization::AuthorizationService},
    AppState,
};

pub async fn list_members(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_membership(&state.db, auth.user_id, org_id).await?;
    let members = MembershipRepository::list_members(&state.db, org_id).await?;
    Ok(Json(json!({ "members": members })))
}

pub async fn add_member(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<AddMemberRequest>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "member:add").await?;

    // Verify target user exists
    let _ = UserRepository::find_by_id(&state.db, req.user_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", req.user_id)))?;

    // Idempotent — don't fail if already a member
    if MembershipRepository::find(&state.db, req.user_id, org_id).await?.is_some() {
        return Err(AppError::Conflict("User is already a member of this organization".to_string()));
    }

    let membership = MembershipRepository::add_member(&state.db, req.user_id, org_id).await?;

    AuditService::user_action(
        &state.db,
        auth.user_id,
        action::MEMBER_ADDED,
        "membership",
        Some(membership.id),
        Some(org_id),
        None,
    )
    .await;

    Ok(Json(json!({ "membership": membership })))
}

pub async fn remove_member(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "member:remove").await?;

    let removed = MembershipRepository::remove_member(&state.db, user_id, org_id).await?;
    if !removed {
        return Err(AppError::NotFound("Membership not found".to_string()));
    }

    AuditService::user_action(
        &state.db, auth.user_id, action::MEMBER_REMOVED,
        "membership", None, Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "message": "Member removed" })))
}

pub async fn assign_role_to_member(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, user_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AssignRoleRequest>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "role:assign").await?;

    let membership = MembershipRepository::find(&state.db, user_id, org_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User is not a member of this organization".to_string()))?;

    // Verify the role belongs to this org
    let role = RoleRepository::find_by_id(&state.db, req.role_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Role {} not found", req.role_id)))?;

    if role.organization_id != org_id {
        return Err(AppError::BadRequest("Role does not belong to this organization".to_string()));
    }

    MembershipRepository::assign_role(&state.db, membership.id, req.role_id).await?;

    AuditService::user_action(
        &state.db, auth.user_id, action::MEMBER_ROLE_ASSIGNED,
        "membership", Some(membership.id), Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "message": "Role assigned successfully" })))
}

pub async fn remove_role_from_member(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path((org_id, user_id, role_id)): Path<(Uuid, Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(&state.db, auth.user_id, org_id, "role:assign").await?;

    let membership = MembershipRepository::find(&state.db, user_id, org_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Membership not found".to_string()))?;

    let removed = MembershipRepository::remove_role(&state.db, membership.id, role_id).await?;
    if !removed {
        return Err(AppError::NotFound("Role assignment not found".to_string()));
    }

    AuditService::user_action(
        &state.db, auth.user_id, action::MEMBER_ROLE_REMOVED,
        "membership", Some(membership.id), Some(org_id), None,
    )
    .await;

    Ok(Json(json!({ "message": "Role removed from member" })))
}

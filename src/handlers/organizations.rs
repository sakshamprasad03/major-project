use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthenticatedUser,
    models::{
        audit_log::action,
        organization::{CreateOrganizationRequest, OrgListParams, UpdateOrganizationRequest},
    },
    services::{audit::AuditService, authorization::AuthorizationService, organization::OrganizationService},
    AppState,
};

pub async fn create_organization(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<CreateOrganizationRequest>,
) -> AppResult<Json<Value>> {
    if req.name.trim().is_empty() {
        return Err(AppError::Validation("Organization name is required".to_string()));
    }

    let org = OrganizationService::create(&state.db, req, auth.user_id).await?;

    AuditService::user_action(
        &state.db,
        auth.user_id,
        action::ORG_CREATED,
        "organization",
        Some(org.id),
        Some(org.id),
        None,
    )
    .await;

    Ok(Json(json!({ "organization": org })))
}

pub async fn list_organizations(
    State(state): State<AppState>,
    _auth: AuthenticatedUser,
    Query(params): Query<OrgListParams>,
) -> AppResult<Json<Value>> {
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).min(100);
    let result = OrganizationService::list(&state.db, page, per_page, params.search.as_deref()).await?;
    Ok(Json(json!(result)))
}

pub async fn get_organization(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_membership(&state.db, auth.user_id, org_id).await?;
    let org = OrganizationService::get(&state.db, org_id).await?;
    Ok(Json(json!({ "organization": org })))
}

pub async fn update_organization(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<UpdateOrganizationRequest>,
) -> AppResult<Json<Value>> {
    AuthorizationService::require_permission(
        &state.db,
        auth.user_id,
        org_id,
        "organization:update",
    )
    .await?;

    let org = OrganizationService::update(&state.db, org_id, req).await?;

    AuditService::user_action(
        &state.db,
        auth.user_id,
        action::ORG_UPDATED,
        "organization",
        Some(org.id),
        Some(org.id),
        None,
    )
    .await;

    Ok(Json(json!({ "organization": org })))
}

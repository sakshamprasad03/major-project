use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthenticatedUser,
    models::audit_log::action,
    repositories::session::SessionRepository,
    services::audit::AuditService,
    AppState,
};

pub async fn list_sessions(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> AppResult<Json<Value>> {
    let sessions = SessionRepository::list_active_for_user(&state.db, auth.user_id).await?;
    Ok(Json(json!({ "sessions": sessions })))
}

pub async fn revoke_session(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(session_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    let revoked = SessionRepository::revoke(&state.db, session_id, auth.user_id).await?;
    if !revoked {
        return Err(AppError::NotFound("Session not found".to_string()));
    }

    AuditService::user_action(
        &state.db, auth.user_id, action::SESSION_REVOKED,
        "session", Some(session_id), None, None,
    )
    .await;

    Ok(Json(json!({ "message": "Session revoked" })))
}

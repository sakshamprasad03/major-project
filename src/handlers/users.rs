use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthenticatedUser,
    models::user::{UpdateProfileRequest, UserProfile},
    repositories::user::UserRepository,
    AppState,
};

pub async fn get_me(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> AppResult<Json<Value>> {
    let user = UserRepository::find_by_id(&state.db, auth.user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let profile = UserProfile {
        id: user.id,
        email: user.email,
        username: user.username,
        first_name: user.first_name,
        last_name: user.last_name,
        is_active: user.is_active,
        created_at: user.created_at,
        updated_at: user.updated_at,
    };

    Ok(Json(json!({ "user": profile })))
}

pub async fn update_me(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<Json<Value>> {
    let user = UserRepository::update(
        &state.db,
        auth.user_id,
        req.first_name.as_ref().map(|s| Some(s.as_str())),
        req.last_name.as_ref().map(|s| Some(s.as_str())),
        req.username.as_deref(),
    )
    .await?;

    let profile = UserProfile {
        id: user.id,
        email: user.email,
        username: user.username,
        first_name: user.first_name,
        last_name: user.last_name,
        is_active: user.is_active,
        created_at: user.created_at,
        updated_at: user.updated_at,
    };

    Ok(Json(json!({ "user": profile })))
}

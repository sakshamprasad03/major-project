use axum::{extract::State, http::HeaderMap, Json};
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::{extract_ip, extract_user_agent},
    models::{
        audit_log::action,
        user::{LoginRequest, RefreshRequest, RegisterRequest, UserProfile},
    },
    repositories::{session::SessionRepository, user::UserRepository},
    services::{
        audit::AuditService,
        auth::{hash_token, JwtService, PasswordService},
    },
    AppState,
};

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<RegisterRequest>,
) -> AppResult<Json<Value>> {
    // Validate input
    if req.email.is_empty() || !req.email.contains('@') {
        return Err(AppError::Validation("Invalid email address".to_string()));
    }
    PasswordService::validate_strength(&req.password).map_err(AppError::Validation)?;
    if req.username.len() < 3 {
        return Err(AppError::Validation(
            "Username must be at least 3 characters".to_string(),
        ));
    }

    if UserRepository::email_exists(&state.db, &req.email).await? {
        return Err(AppError::Conflict("Email is already registered".to_string()));
    }
    if UserRepository::username_exists(&state.db, &req.username).await? {
        return Err(AppError::Conflict("Username is already taken".to_string()));
    }

    let password_hash = PasswordService::hash(&req.password)?;
    let user = UserRepository::create(
        &state.db,
        &req.email,
        &req.username,
        &password_hash,
        req.first_name.as_deref(),
        req.last_name.as_deref(),
    )
    .await?;

    let (access_token, refresh_token) = issue_token_pair(&state, user.id).await?;

    let ip = extract_ip(&headers);
    AuditService::user_action(
        &state.db,
        user.id,
        action::USER_REGISTERED,
        "user",
        Some(user.id),
        None,
        ip,
    )
    .await;

    let profile = to_profile(&user);
    Ok(Json(json!({
        "access_token": access_token,
        "refresh_token": refresh_token,
        "token_type": "Bearer",
        "expires_in": state.config.jwt.access_token_expiry_secs,
        "user": profile
    })))
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<Value>> {
    let user = UserRepository::find_by_email(&state.db, &req.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

    if !user.is_active {
        return Err(AppError::Unauthorized("Account is inactive".to_string()));
    }

    if !PasswordService::verify(&req.password, &user.password_hash)? {
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let (access_token, refresh_token) = issue_token_pair_with_meta(
        &state,
        user.id,
        extract_user_agent(&headers).as_deref(),
        extract_ip(&headers).as_deref(),
    )
    .await?;

    let ip = extract_ip(&headers);
    AuditService::user_action(
        &state.db,
        user.id,
        action::USER_LOGGED_IN,
        "user",
        Some(user.id),
        None,
        ip,
    )
    .await;

    let profile = to_profile(&user);
    Ok(Json(json!({
        "access_token": access_token,
        "refresh_token": refresh_token,
        "token_type": "Bearer",
        "expires_in": state.config.jwt.access_token_expiry_secs,
        "user": profile
    })))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> AppResult<Json<Value>> {
    // Validate token signature + expiry first
    let _claims = JwtService::decode_refresh_token(&req.refresh_token, &state.config.jwt)?;
    let refresh_hash = hash_token(&req.refresh_token);

    let session = SessionRepository::find_by_token_hash(&state.db, &refresh_hash)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Session not found or already revoked".to_string()))?;

    // Rotate: revoke old, issue new pair
    SessionRepository::revoke_by_token_hash(&state.db, &refresh_hash).await?;

    let (access_token, new_refresh) = issue_token_pair_with_meta(
        &state,
        session.user_id,
        session.user_agent.as_deref(),
        session.ip_address.as_deref(),
    )
    .await?;

    Ok(Json(json!({
        "access_token": access_token,
        "refresh_token": new_refresh,
        "token_type": "Bearer",
        "expires_in": state.config.jwt.access_token_expiry_secs
    })))
}

pub async fn logout(
    State(state): State<AppState>,
    Json(req): Json<Value>,
) -> AppResult<Json<Value>> {
    if let Some(rt) = req.get("refresh_token").and_then(|v| v.as_str()) {
        let hash = hash_token(rt);
        SessionRepository::revoke_by_token_hash(&state.db, &hash).await?;
    }
    Ok(Json(json!({ "message": "Logged out successfully" })))
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Generate an access + refresh token pair and persist the session atomically.
/// Strategy: pre-generate a session_id (UUID), build the refresh token with it,
/// hash it, then INSERT the session with the real hash in one query — no placeholder needed.
async fn issue_token_pair(state: &AppState, user_id: Uuid) -> AppResult<(String, String)> {
    issue_token_pair_with_meta(state, user_id, None, None).await
}

async fn issue_token_pair_with_meta(
    state: &AppState,
    user_id: Uuid,
    user_agent: Option<&str>,
    ip_address: Option<&str>,
) -> AppResult<(String, String)> {
    // Pre-generate the session ID so we can sign it into the refresh token
    // before inserting the session row — no two-step update needed.
    let session_id = Uuid::new_v4();
    let access_token = JwtService::generate_access_token(user_id, &state.config.jwt)?;
    let refresh_token =
        JwtService::generate_refresh_token(user_id, session_id, &state.config.jwt)?;
    let refresh_hash = hash_token(&refresh_token);
    let expires_at = Utc::now() + state.config.jwt.refresh_token_duration();

    // Single INSERT with the real hash — atomic, no placeholder
    sqlx::query!(
        r#"INSERT INTO sessions (id, user_id, refresh_token_hash, user_agent, ip_address, expires_at)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        session_id,
        user_id,
        refresh_hash,
        user_agent,
        ip_address,
        expires_at
    )
    .execute(&state.db)
    .await?;

    Ok((access_token, refresh_token))
}

fn to_profile(user: &crate::models::user::User) -> UserProfile {
    UserProfile {
        id: user.id,
        email: user.email.clone(),
        username: user.username.clone(),
        first_name: user.first_name.clone(),
        last_name: user.last_name.clone(),
        is_active: user.is_active,
        created_at: user.created_at,
        updated_at: user.updated_at,
    }
}

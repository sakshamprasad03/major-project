//! Integration tests for the IAM platform.
//!
//! These tests require a running PostgreSQL instance.
//! Set DATABASE_URL in the environment before running:
//!
//!   DATABASE_URL=postgres://postgres:postgres@localhost:5432/iam_test cargo test --test integration_tests
//!
//! The tests are isolated: each test function creates unique users/orgs to avoid conflicts.

use std::sync::Arc;

use axum::{body::Body, http::{Request, StatusCode}};
use serde_json::{json, Value};
use tower::ServiceExt; // for `oneshot`
use uuid::Uuid;

/// Build a test app connected to the test database.
async fn build_test_app() -> (axum::Router, sqlx::PgPool) {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/iam_test".to_string());

    let db = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed to connect to test database");

    sqlx::migrate!("./migrations").run(&db).await.expect("Migrations failed");

    let config = iam_platform::config::AppConfig {
        server: iam_platform::config::ServerConfig {
            host: "127.0.0.1".to_string(),
            port: 8080,
        },
        database: iam_platform::config::DatabaseConfig {
            url: db_url,
            max_connections: 5,
        },
        jwt: iam_platform::config::JwtConfig {
            secret: "integration-test-secret-long-enough-to-pass".to_string(),
            access_token_expiry_secs: 900,
            refresh_token_expiry_secs: 86400,
        },
    };

    let state: iam_platform::AppState = Arc::new(iam_platform::AppStateInner {
        db: db.clone(),
        config,
    });

    use iam_platform::routes;
    use tower_http::cors::{CorsLayer, Any};

    let app = axum::Router::new()
        .merge(routes::auth::router())
        .merge(routes::users::router())
        .merge(routes::organizations::router())
        .merge(routes::roles::router())
        .merge(routes::permissions::router())
        .merge(routes::sessions::router())
        .merge(routes::api_keys::router())
        .merge(routes::memberships::router())
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .with_state(state);

    (app, db)
}

fn json_request(method: &str, uri: &str, body: Option<Value>, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("Content-Type", "application/json");

    if let Some(t) = token {
        builder = builder.header("Authorization", format!("Bearer {}", t));
    }

    let body_bytes = match body {
        Some(v) => Body::from(serde_json::to_vec(&v).unwrap()),
        None => Body::empty(),
    };

    builder.body(body_bytes).unwrap()
}

async fn response_json(resp: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap_or(json!({}))
}

// ── Test: Registration flow ───────────────────────────────────────────────────

#[tokio::test]
async fn test_register_success() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();

    let resp = app
        .oneshot(json_request(
            "POST",
            "/auth/register",
            Some(json!({
                "email": format!("test_{}@example.com", unique),
                "username": format!("user_{}", unique),
                "password": "SecurePass1",
                "first_name": "Test"
            })),
            None,
        ))
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = response_json(resp).await;
    assert!(body["access_token"].is_string(), "should have access_token");
    assert!(body["refresh_token"].is_string(), "should have refresh_token");
    assert_eq!(body["token_type"], "Bearer");
}

#[tokio::test]
async fn test_register_duplicate_email_fails() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();
    let email = format!("dup_{}@example.com", unique);

    // First registration
    let _ = app
        .clone()
        .oneshot(json_request(
            "POST", "/auth/register",
            Some(json!({ "email": email, "username": format!("a_{}", unique), "password": "SecurePass1" })),
            None,
        ))
        .await
        .unwrap();

    // Second registration with same email
    let resp = app
        .oneshot(json_request(
            "POST", "/auth/register",
            Some(json!({ "email": email, "username": format!("b_{}", unique), "password": "SecurePass1" })),
            None,
        ))
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

// ── Test: Login flow ──────────────────────────────────────────────────────────

#[tokio::test]
async fn test_login_success() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();
    let email = format!("login_{}@example.com", unique);

    // Register first
    let _ = app.clone().oneshot(json_request(
        "POST", "/auth/register",
        Some(json!({ "email": email, "username": format!("u_{}", unique), "password": "SecurePass1" })),
        None,
    )).await.unwrap();

    // Login
    let resp = app.oneshot(json_request(
        "POST", "/auth/login",
        Some(json!({ "email": email, "password": "SecurePass1" })),
        None,
    )).await.unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = response_json(resp).await;
    assert!(body["access_token"].is_string());
}

#[tokio::test]
async fn test_login_wrong_password() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();
    let email = format!("wp_{}@example.com", unique);

    let _ = app.clone().oneshot(json_request(
        "POST", "/auth/register",
        Some(json!({ "email": email, "username": format!("wp_{}", unique), "password": "SecurePass1" })),
        None,
    )).await.unwrap();

    let resp = app.oneshot(json_request(
        "POST", "/auth/login",
        Some(json!({ "email": email, "password": "WrongPass9" })),
        None,
    )).await.unwrap();

    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

// ── Test: Protected endpoints require auth ────────────────────────────────────

#[tokio::test]
async fn test_get_me_requires_auth() {
    let (app, _db) = build_test_app().await;

    let resp = app
        .oneshot(json_request("GET", "/users/me", None, None))
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_get_me_with_valid_token() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();
    let email = format!("me_{}@example.com", unique);

    let reg_resp = app.clone().oneshot(json_request(
        "POST", "/auth/register",
        Some(json!({ "email": email, "username": format!("me_{}", unique), "password": "SecurePass1" })),
        None,
    )).await.unwrap();
    let reg_body = response_json(reg_resp).await;
    let token = reg_body["access_token"].as_str().unwrap();

    let resp = app.oneshot(json_request("GET", "/users/me", None, Some(token))).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = response_json(resp).await;
    assert_eq!(body["user"]["email"], email);
}

// ── Test: Organization lifecycle ──────────────────────────────────────────────

#[tokio::test]
async fn test_create_organization() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();

    let reg_resp = app.clone().oneshot(json_request(
        "POST", "/auth/register",
        Some(json!({ "email": format!("org_{}@example.com", unique), "username": format!("org_{}", unique), "password": "SecurePass1" })),
        None,
    )).await.unwrap();
    let token = response_json(reg_resp).await["access_token"].as_str().unwrap().to_string();

    let resp = app.oneshot(json_request(
        "POST", "/organizations",
        Some(json!({ "name": format!("Org {}", unique) })),
        Some(&token),
    )).await.unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = response_json(resp).await;
    assert!(body["organization"]["id"].is_string());
    assert_eq!(body["organization"]["name"], format!("Org {}", unique));
}

// ── Test: Refresh token flow ──────────────────────────────────────────────────

#[tokio::test]
async fn test_token_refresh() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();

    let reg_resp = app.clone().oneshot(json_request(
        "POST", "/auth/register",
        Some(json!({ "email": format!("ref_{}@example.com", unique), "username": format!("ref_{}", unique), "password": "SecurePass1" })),
        None,
    )).await.unwrap();
    let reg_body = response_json(reg_resp).await;
    let refresh_token = reg_body["refresh_token"].as_str().unwrap().to_string();

    let resp = app.oneshot(json_request(
        "POST", "/auth/refresh",
        Some(json!({ "refresh_token": refresh_token })),
        None,
    )).await.unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = response_json(resp).await;
    assert!(body["access_token"].is_string());
    assert!(body["refresh_token"].is_string());
    // New refresh token should differ from old one (token rotation)
    assert_ne!(body["refresh_token"].as_str().unwrap(), refresh_token);
}

// ── Test: Session management ──────────────────────────────────────────────────

#[tokio::test]
async fn test_list_sessions() {
    let (app, _db) = build_test_app().await;
    let unique = Uuid::new_v4().to_string()[..8].to_string();

    let reg_resp = app.clone().oneshot(json_request(
        "POST", "/auth/register",
        Some(json!({ "email": format!("sess_{}@example.com", unique), "username": format!("sess_{}", unique), "password": "SecurePass1" })),
        None,
    )).await.unwrap();
    let token = response_json(reg_resp).await["access_token"].as_str().unwrap().to_string();

    let resp = app.oneshot(json_request("GET", "/sessions", None, Some(&token))).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = response_json(resp).await;
    assert!(body["sessions"].is_array());
}

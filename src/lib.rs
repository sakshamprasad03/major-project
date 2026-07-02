// lib.rs re-exports everything the integration test suite needs.
// The binary (main.rs) is the actual entrypoint; this crate root enables
// `use iam_platform::...` from tests/.

pub mod config;
pub mod errors;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod services;

use std::sync::Arc;
use crate::config::AppConfig;

pub type AppState = Arc<AppStateInner>;

pub struct AppStateInner {
    pub db: sqlx::PgPool,
    pub config: AppConfig,
}

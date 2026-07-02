use axum::{routing::post, Router};
use crate::{handlers::auth, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login",    post(auth::login))
        .route("/auth/refresh",  post(auth::refresh))
        .route("/auth/logout",   post(auth::logout))
}

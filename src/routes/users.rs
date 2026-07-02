use axum::{routing::get, Router};
use crate::{handlers::users, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users/me", get(users::get_me).patch(users::update_me))
}

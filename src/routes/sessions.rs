use axum::{routing::{delete, get}, Router};
use crate::{handlers::sessions, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/sessions", get(sessions::list_sessions))
        .route("/sessions/:session_id", delete(sessions::revoke_session))
}

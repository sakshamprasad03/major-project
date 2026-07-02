use axum::{routing::{delete, get, post}, Router};
use crate::{handlers::api_keys, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/organizations/:org_id/api-keys",
            get(api_keys::list_api_keys).post(api_keys::create_api_key),
        )
        .route(
            "/organizations/:org_id/api-keys/:key_id",
            delete(api_keys::revoke_api_key),
        )
}

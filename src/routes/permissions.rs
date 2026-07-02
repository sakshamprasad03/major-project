use axum::{routing::get, Router};
use crate::{handlers::permissions, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/permissions",
            get(permissions::list_permissions).post(permissions::create_permission),
        )
        .route("/permissions/check", get(permissions::check_permission))
        .route(
            "/organizations/:org_id/permissions",
            get(permissions::get_user_permissions_in_org),
        )
}

use axum::{routing::{delete, get, post}, Router};
use crate::{handlers::memberships, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/organizations/:org_id/members",
            get(memberships::list_members).post(memberships::add_member),
        )
        .route(
            "/organizations/:org_id/members/:user_id",
            delete(memberships::remove_member),
        )
        .route(
            "/organizations/:org_id/members/:user_id/roles",
            post(memberships::assign_role_to_member),
        )
        .route(
            "/organizations/:org_id/members/:user_id/roles/:role_id",
            delete(memberships::remove_role_from_member),
        )
}

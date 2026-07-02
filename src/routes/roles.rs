use axum::{routing::{delete, get, post}, Router};
use crate::{handlers::roles, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/organizations/:org_id/roles",
            get(roles::list_roles).post(roles::create_role),
        )
        .route(
            "/organizations/:org_id/roles/:role_id",
            get(roles::get_role)
                .patch(roles::update_role)
                .delete(roles::delete_role),
        )
        .route(
            "/organizations/:org_id/roles/:role_id/permissions",
            post(roles::assign_permissions_to_role),
        )
}

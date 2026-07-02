use axum::{routing::get, Router};
use crate::{handlers::organizations, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/organizations",
            get(organizations::list_organizations).post(organizations::create_organization),
        )
        .route(
            "/organizations/:org_id",
            get(organizations::get_organization).patch(organizations::update_organization),
        )
}

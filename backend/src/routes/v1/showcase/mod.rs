//! Public project showcase API v1 route composition (`/api/v1/showcase`).

pub mod get_project;
pub mod list_projects;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::from_fn_with_state;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::middleware::rate_limit::rate_limit_public_global;
use crate::state::AppState;

/// Composes public `/api/v1/showcase/*` routes with `Cache-Control: no-store` and global rate limiting.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(list_projects::router())
        .merge(get_project::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_public_global))
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

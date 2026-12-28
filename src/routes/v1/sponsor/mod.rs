//! Sponsor portal API v1 route composition (`/api/v1/sponsor`).

pub mod export_projects;
pub mod get_project;
pub mod list_projects;
pub mod stats;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::from_fn_with_state;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::middleware::rbac::require_sponsor_middleware;
use crate::state::AppState;

/// Composes `/api/v1/sponsor/*` routes gated by `SPONSOR` RBAC and `Cache-Control: no-store`.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(stats::router())
        .merge(export_projects::router())
        .merge(list_projects::router())
        .merge(get_project::router())
        .route_layer(from_fn_with_state(
            state.clone(),
            require_sponsor_middleware,
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

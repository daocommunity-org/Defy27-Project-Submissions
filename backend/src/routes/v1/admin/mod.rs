//! Administrative API v1 route aggregation (`/api/v1/admin/*`).

pub mod access;
pub mod event;
pub mod exports;
pub mod projects;
pub mod sponsors;
pub mod stats;
pub mod teams;
pub mod tracks;
pub mod users;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::state::AppState;

/// Aggregates `/api/v1/admin/*` routes and enforces `Cache-Control: no-store`.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .nest("/sponsors", sponsors::router(state))
        .nest("/access", access::router(state))
        .nest("/event", event::router(state))
        .nest("/exports", exports::router(state))
        .nest("/projects", projects::router(state))
        .nest("/stats", stats::router(state))
        .nest("/teams", teams::router(state))
        .nest("/tracks", tracks::router(state))
        .nest("/users", users::router(state))
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

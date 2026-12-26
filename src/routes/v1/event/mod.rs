//! Public event route composition (`/api/v1/event`).

pub mod get;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::state::AppState;

/// Composes `/api/v1/event` routes with `Cache-Control: no-store` so countdown/lock
/// state is always authoritative from the server.
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(get::router())
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

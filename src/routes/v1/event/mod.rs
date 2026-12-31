//! Public event route composition (`/api/v1/event`).

pub mod get;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::from_fn_with_state;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::middleware::rate_limit::rate_limit_public_global;
use crate::state::AppState;

/// Composes `/api/v1/event` routes with `Cache-Control: no-store` so countdown/lock
/// state is always authoritative from the server, plus the global public circuit breaker.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(get::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_public_global))
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

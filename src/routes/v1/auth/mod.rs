//! Authentication route aggregation for API v1.

pub mod csrf;
pub mod google_callback;
pub mod google_start;
pub mod logout;
pub mod logout_all;
pub mod me;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::MAX_EMPTY_POST_BODY_BYTES;
use crate::middleware::rate_limit::{
    rate_limit_auth_read, rate_limit_auth_write, rate_limit_oauth_global,
};
use crate::state::AppState;

/// Aggregates all v1 auth routes (`/auth/*`).
///
/// - OAuth start/callback: global circuit breaker ([`rate_limit_oauth_global`]).
/// - `me`, `csrf`: per-user [`rate_limit_auth_read`].
/// - Unsafe state-changing routes (`logout`, `logout-all`): session auth + CSRF + Origin
///   via [`require_csrf_middleware`], per-user [`rate_limit_auth_write`], and `4 KiB` body limit.
pub fn router(state: &AppState) -> Router<AppState> {
    let oauth_routes = Router::new()
        .merge(google_start::router())
        .merge(google_callback::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_oauth_global));

    let auth_reads = Router::new()
        .merge(me::router())
        .merge(csrf::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_read));

    let protected_writes = Router::new()
        .merge(logout::router())
        .merge(logout_all::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_EMPTY_POST_BODY_BYTES));

    Router::new()
        .merge(oauth_routes)
        .merge(auth_reads)
        .merge(protected_writes)
}

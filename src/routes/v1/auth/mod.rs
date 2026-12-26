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
use crate::state::AppState;

/// Aggregates all v1 auth routes (`/auth/*`).
///
/// Unsafe state-changing routes (`logout`, `logout-all`) enforce session auth + CSRF + Origin
/// via [`require_csrf_middleware`] and a tight `4 KiB` body limit.
pub fn router(state: &AppState) -> Router<AppState> {
    let protected_writes = Router::new()
        .merge(logout::router())
        .merge(logout_all::router())
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_EMPTY_POST_BODY_BYTES));

    Router::new()
        .merge(google_start::router())
        .merge(google_callback::router())
        .merge(me::router())
        .merge(csrf::router())
        .merge(protected_writes)
}

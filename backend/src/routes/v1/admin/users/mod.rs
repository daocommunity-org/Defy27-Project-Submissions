//! Administrative user account kill-switch route composition (`/api/v1/admin/users`).

pub mod disable;
pub mod enable;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::MAX_JSON_BODY_BYTES;
use crate::middleware::rate_limit::rate_limit_auth_write;
use crate::middleware::rbac::require_admin_middleware;
use crate::state::AppState;

/// Composes root `ADMIN`-only CSRF-protected `/api/v1/admin/users` kill-switch routes with `AuthWrite` rate limiting.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(disable::router())
        .merge(enable::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES))
}

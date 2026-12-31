//! Administrative event settings route composition (`/api/v1/admin/event`).

pub mod update;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::MAX_EVENT_BODY_BYTES;
use crate::middleware::rate_limit::rate_limit_auth_write;
use crate::middleware::rbac::require_admin_middleware;
use crate::state::AppState;

/// Composes `/api/v1/admin/event` routes:
/// - `PATCH /`: root `ADMIN` only + CSRF enforcement + `AuthWrite` limit + `256 KiB` body limit
///   (headroom for up to `50,000` multi-byte UTF-8 / escaped Markdown chars).
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(update::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_EVENT_BODY_BYTES))
}

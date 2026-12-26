//! Administrative event settings route composition (`/api/v1/admin/event`).

pub mod update;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::MAX_JSON_BODY_BYTES;
use crate::middleware::rbac::require_admin_middleware;
use crate::state::AppState;

/// Composes `/api/v1/admin/event` routes:
/// - `PATCH /`: root `ADMIN` only + CSRF enforcement + `64 KiB` body limit.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(update::router())
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES))
}

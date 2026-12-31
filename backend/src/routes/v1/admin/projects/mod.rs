//! Administrative project management route composition (`/api/v1/admin/projects`).

pub mod assign_award;
pub mod disqualify;
pub mod get;
pub mod list;
pub mod reinstate;
pub mod remove_award;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::{MAX_EMPTY_POST_BODY_BYTES, MAX_JSON_BODY_BYTES};
use crate::middleware::rate_limit::{rate_limit_auth_read, rate_limit_auth_write};
use crate::middleware::rbac::{require_admin_middleware, require_oc_or_admin_middleware};
use crate::state::AppState;

/// Composes `/api/v1/admin/projects` routes with RBAC (`OC`/`ADMIN` reads, root `ADMIN` writes), rate limiting, and CSRF.
pub fn router(state: &AppState) -> Router<AppState> {
    let reads = Router::new()
        .merge(list::router())
        .merge(get::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_read))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ));

    let json_writes = Router::new()
        .merge(assign_award::router())
        .merge(disqualify::router())
        .merge(reinstate::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    let empty_writes = Router::new()
        .merge(remove_award::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_EMPTY_POST_BODY_BYTES));

    Router::new()
        .merge(reads)
        .merge(json_writes)
        .merge(empty_writes)
}

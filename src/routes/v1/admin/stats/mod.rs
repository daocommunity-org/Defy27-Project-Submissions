//! Organizer dashboard stats route composition (`/api/v1/admin/stats`).

pub mod get;

use axum::Router;
use axum::middleware::from_fn_with_state;

use crate::middleware::rate_limit::rate_limit_auth_read;
use crate::middleware::rbac::require_oc_or_admin_middleware;
use crate::state::AppState;

/// Composes `/api/v1/admin/stats` routes (`OC` or root `ADMIN`; `AuthRead` limit; inherits `Cache-Control: no-store`).
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(get::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_read))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ))
}

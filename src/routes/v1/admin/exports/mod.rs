//! Administrative CSV export route composition (`/api/v1/admin/exports`).

pub mod projects;
pub mod teams;

use axum::Router;
use axum::middleware::from_fn_with_state;

use crate::middleware::rbac::require_oc_or_admin_middleware;
use crate::state::AppState;

/// Composes `/api/v1/admin/exports` routes (`OC` or root `ADMIN`; inherits `Cache-Control: no-store`).
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(teams::router())
        .merge(projects::router())
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ))
}

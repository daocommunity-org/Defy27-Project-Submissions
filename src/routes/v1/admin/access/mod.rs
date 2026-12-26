//! Allowlist access management route composition (`/api/v1/admin/access`).

pub mod create;
pub mod import;
pub mod list;
pub mod restore;
pub mod revoke;
pub mod update_email;
pub mod update_role;

use axum::Router;
use axum::middleware::from_fn_with_state;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::rbac::{require_admin_middleware, require_oc_or_admin_middleware};
use crate::state::AppState;

/// Composes `/api/v1/admin/access` routes with role and CSRF middleware:
/// - `GET /`: `OC` or `ADMIN`.
/// - `POST /`, `POST /import`, `PATCH /{id}/email`, `POST /{id}/revoke`, `POST /{id}/restore`: `OC` or `ADMIN` + CSRF.
/// - `PATCH /{id}` (role change): root `ADMIN` only + CSRF.
pub fn router(state: &AppState) -> Router<AppState> {
    let staff_reads = Router::new()
        .merge(list::router())
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ));

    let staff_writes = Router::new()
        .merge(create::router())
        .merge(import::router())
        .merge(update_email::router())
        .merge(revoke::router())
        .merge(restore::router())
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ));

    let admin_writes = Router::new()
        .merge(update_role::router())
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware));

    Router::new()
        .merge(staff_reads)
        .merge(staff_writes)
        .merge(admin_writes)
}

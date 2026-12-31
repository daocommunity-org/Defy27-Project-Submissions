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
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::{MAX_BULK_IMPORT_BODY_BYTES, MAX_JSON_BODY_BYTES};
use crate::middleware::rate_limit::{rate_limit_auth_read, rate_limit_auth_write};
use crate::middleware::rbac::{require_admin_middleware, require_oc_or_admin_middleware};
use crate::state::AppState;

/// Composes `/api/v1/admin/access` routes with role, CSRF, rate-limit, and body-size middleware:
/// - `GET /`: `OC` or `ADMIN`.
/// - `POST /`, `PATCH /{id}/email`, `POST /{id}/revoke`, `POST /{id}/restore`: `OC` or `ADMIN` + CSRF + `64 KiB` limit.
/// - `POST /import`: `OC` or `ADMIN` + CSRF + `512 KiB` limit.
/// - `PATCH /{id}` (role change): root `ADMIN` only + CSRF + `64 KiB` limit.
pub fn router(state: &AppState) -> Router<AppState> {
    let staff_reads = Router::new()
        .merge(list::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_read))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ));

    let staff_writes = Router::new()
        .merge(create::router())
        .merge(update_email::router())
        .merge(revoke::router())
        .merge(restore::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    let import_writes = Router::new()
        .merge(import::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ))
        .layer(RequestBodyLimitLayer::new(MAX_BULK_IMPORT_BODY_BYTES));

    let admin_writes = Router::new()
        .merge(update_role::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    Router::new()
        .merge(staff_reads)
        .merge(staff_writes)
        .merge(import_writes)
        .merge(admin_writes)
}

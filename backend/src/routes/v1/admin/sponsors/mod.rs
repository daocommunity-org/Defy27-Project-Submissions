//! Sponsor organization route composition (`/api/v1/admin/sponsors`).

pub mod create;
pub mod get;
pub mod list;
pub mod update;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::MAX_JSON_BODY_BYTES;
use crate::middleware::rate_limit::{rate_limit_auth_read, rate_limit_auth_write};
use crate::middleware::rbac::{require_admin_middleware, require_oc_or_admin_middleware};
use crate::state::AppState;

/// Composes `/api/v1/admin/sponsors` routes:
/// - Reads (`GET`): `OC` or `ADMIN` (`AuthRead` limit).
/// - Writes (`POST`, `PATCH`): root `ADMIN` only + CSRF enforcement + `AuthWrite` limit + `64 KiB` body limit.
pub fn router(state: &AppState) -> Router<AppState> {
    let reads = Router::new()
        .merge(list::router())
        .merge(get::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_read))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_oc_or_admin_middleware,
        ));

    let writes = Router::new()
        .merge(create::router())
        .merge(update::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    Router::new().merge(reads).merge(writes)
}

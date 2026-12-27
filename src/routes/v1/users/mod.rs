//! User profile route composition (`/api/v1/users`).

pub mod get_me;
pub mod get_public;
pub mod update_me;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::MAX_JSON_BODY_BYTES;
use crate::state::AppState;

/// Composes `/api/v1/users` routes (`Cache-Control: no-store`):
/// - `GET /me`: authenticated user profile (all roles).
/// - `PATCH /me`: CSRF-protected profile update (`64 KiB` limit, all roles).
/// - `GET /{user_id}`: public-safe user profile lookup (no `email`).
pub fn router(state: &AppState) -> Router<AppState> {
    let writes = Router::new()
        .merge(update_me::router())
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    Router::new()
        .merge(get_me::router())
        .merge(get_public::router())
        .merge(writes)
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

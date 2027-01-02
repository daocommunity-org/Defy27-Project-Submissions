//! Admin track and prize route composition (`/api/v1/admin/tracks`).

pub mod create_prize;
pub mod create_track;
pub mod delete_prize;
pub mod delete_track;
pub mod update_prize;
pub mod update_track;

use axum::Router;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::{
    MAX_EMPTY_POST_BODY_BYTES, MAX_EVENT_BODY_BYTES, MAX_JSON_BODY_BYTES,
};
use crate::middleware::rate_limit::rate_limit_auth_write;
use crate::middleware::rbac::require_admin_middleware;
use crate::state::AppState;

/// Composes root `ADMIN`-only `/api/v1/admin/tracks` routes with CSRF, `AuthWrite` rate limit, and tight body limits.
pub fn router(state: &AppState) -> Router<AppState> {
    let track_writes = Router::new()
        .merge(create_track::router())
        .merge(update_track::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_EVENT_BODY_BYTES));

    let prize_writes = Router::new()
        .merge(create_prize::router())
        .merge(update_prize::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    let empty_writes = Router::new()
        .merge(delete_track::router())
        .merge(delete_prize::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(state.clone(), require_admin_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_EMPTY_POST_BODY_BYTES));

    Router::new()
        .merge(track_writes)
        .merge(prize_writes)
        .merge(empty_writes)
}

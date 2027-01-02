//! Participant project route composition (`/api/v1/projects`).

pub mod create;
pub mod get_me;
pub mod submit;
pub mod update_me;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::{MAX_BULK_IMPORT_BODY_BYTES, MAX_JSON_BODY_BYTES};
use crate::middleware::rate_limit::{rate_limit_auth_read, rate_limit_auth_write};
use crate::middleware::rbac::require_participant_middleware;
use crate::state::AppState;

/// Composes `/api/v1/projects` routes (`PARTICIPANT` only, `Cache-Control: no-store`):
/// - `GET /me`: read caller's team project and readiness checklist (`AuthRead` limit).
/// - `POST /`, `PATCH /me`: CSRF + `512 KiB` rich Markdown JSON body limit + `AuthWrite` limit.
/// - `POST /me/submit`: CSRF + `64 KiB` body limit + `AuthWrite` limit.
pub fn router(state: &AppState) -> Router<AppState> {
    let reads = Router::new()
        .merge(get_me::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_read))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_participant_middleware,
        ));

    let rich_writes = Router::new()
        .merge(create::router())
        .merge(update_me::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_participant_middleware,
        ))
        .layer(RequestBodyLimitLayer::new(MAX_BULK_IMPORT_BODY_BYTES));

    let submit_writes = Router::new()
        .merge(submit::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_auth_write))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_participant_middleware,
        ))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    Router::new()
        .merge(reads)
        .merge(rich_writes)
        .merge(submit_writes)
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

//! Participant team route composition (`/api/v1/teams`).

pub mod create;
pub mod disband;
pub mod get_me;
pub mod join;
pub mod leave;
pub mod remove_member;
pub mod update;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::from_fn_with_state;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::http::{MAX_EMPTY_POST_BODY_BYTES, MAX_JSON_BODY_BYTES};
use crate::middleware::rbac::require_participant_middleware;
use crate::state::AppState;

/// Composes `/api/v1/teams` routes (`PARTICIPANT` only, `Cache-Control: no-store`):
/// - `GET /me`: read own team.
/// - JSON writes (`POST /`, `POST /join`, `PATCH /{team_id}`): CSRF + `64 KiB` limit.
/// - Body-less writes (`POST /leave`, `DELETE /{team_id}`, `DELETE /{team_id}/members/{user_id}`): CSRF + `4 KiB` limit.
pub fn router(state: &AppState) -> Router<AppState> {
    let reads = Router::new()
        .merge(get_me::router())
        .route_layer(from_fn_with_state(
            state.clone(),
            require_participant_middleware,
        ));

    let json_writes = Router::new()
        .merge(create::router())
        .merge(join::router())
        .merge(update::router())
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_participant_middleware,
        ))
        .layer(RequestBodyLimitLayer::new(MAX_JSON_BODY_BYTES));

    let empty_writes = Router::new()
        .merge(leave::router())
        .merge(disband::router())
        .merge(remove_member::router())
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .route_layer(from_fn_with_state(
            state.clone(),
            require_participant_middleware,
        ))
        .layer(RequestBodyLimitLayer::new(MAX_EMPTY_POST_BODY_BYTES));

    Router::new()
        .merge(reads)
        .merge(json_writes)
        .merge(empty_writes)
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

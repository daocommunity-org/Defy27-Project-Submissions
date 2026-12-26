//! Top-level application router composition across API versions.

pub mod v1;

use axum::Router;

use crate::middleware::http_layers::apply_http_layers;
use crate::state::AppState;

/// Builds the top-level application router by composing all versioned API routers,
/// attaching the shared [`AppState`], and applying the `tower-http` middleware stack.
/// Future versions (e.g. `v2`, `v3`) can be mounted here via `.nest("/api/v2", v2::router(&state))`.
pub fn create_router(state: AppState) -> Router {
    let router = Router::new()
        .merge(v1::root::router())
        .merge(v1::health::router())
        .nest("/api/v1", v1::router(&state))
        .with_state(state.clone());

    apply_http_layers(router, state)
}

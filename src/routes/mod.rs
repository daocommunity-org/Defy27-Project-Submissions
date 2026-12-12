//! Top-level application router composition across API versions.

pub mod v1;

use axum::Router;

/// Builds the top-level application router by composing all versioned API routers.
/// Future versions (e.g. `v2`, `v3`) can be mounted here via `.nest("/api/v2", v2::router())`.
pub fn create_router() -> Router {
    Router::new()
        .merge(v1::root::router())
        .merge(v1::health::router())
        .nest("/api/v1", v1::router())
}

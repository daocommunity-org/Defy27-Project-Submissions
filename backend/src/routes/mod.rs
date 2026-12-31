//! Top-level application router composition across API versions.

pub mod v1;

use axum::Router;
use tower_http::limit::RequestBodyLimitLayer;

use crate::middleware::http::{
    MAX_GLOBAL_BODY_BYTES, MAX_VIDEO_UPLOAD_BODY_BYTES, apply_http_layers_with_body_limit,
};
use crate::state::AppState;

/// Builds the top-level application router by composing all versioned API routers,
/// attaching the shared [`AppState`], and applying the `tower-http` middleware stack.
///
/// Standard routes remain strictly capped at `1 MiB`, while `/api/v1/media/{images,videos}`
/// enforce dedicated `6 MiB` and `52 MiB` multipart limits.
pub fn create_router(state: AppState) -> Router {
    let standard = Router::new()
        .merge(v1::root::router())
        .merge(v1::health::router())
        .nest("/api/v1", v1::router(&state))
        .layer(RequestBodyLimitLayer::new(MAX_GLOBAL_BODY_BYTES));

    let media = Router::new().nest("/api/v1/media", v1::media::router(&state));

    let router = Router::new()
        .merge(standard)
        .merge(media)
        .with_state(state.clone());

    apply_http_layers_with_body_limit(router, state, MAX_VIDEO_UPLOAD_BODY_BYTES)
}

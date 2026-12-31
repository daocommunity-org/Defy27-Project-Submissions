//! Media upload route composition (`/api/v1/media`).

pub mod upload_image;
pub mod upload_video;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::from_fn_with_state;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::middleware::auth::require_csrf_middleware;
use crate::middleware::rate_limit::rate_limit_media_upload;
use crate::state::AppState;

/// Composes `/api/v1/media/{images,videos}` with authenticated CSRF checks, per-user
/// `MediaUpload` rate limiting, `Cache-Control: no-store`, and dedicated multipart limits (`6 MiB` / `52 MiB`).
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(upload_image::router())
        .merge(upload_video::router())
        .route_layer(from_fn_with_state(state.clone(), rate_limit_media_upload))
        .route_layer(from_fn_with_state(state.clone(), require_csrf_middleware))
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

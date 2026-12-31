//! Route definition for `POST /api/v1/media/videos`.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::post;
use tower_http::limit::RequestBodyLimitLayer;

use crate::handlers::v1::media::upload_video_handler;
use crate::middleware::http::MAX_VIDEO_UPLOAD_BODY_BYTES;
use crate::state::AppState;

/// Registers `POST /videos` with Axum's 2 MiB default disabled and a `52 MiB` limit.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/videos", post(upload_video_handler))
        .layer(DefaultBodyLimit::disable())
        .layer(RequestBodyLimitLayer::new(MAX_VIDEO_UPLOAD_BODY_BYTES))
}

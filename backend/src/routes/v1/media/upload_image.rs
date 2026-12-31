//! Route definition for `POST /api/v1/media/images`.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::post;
use tower_http::limit::RequestBodyLimitLayer;

use crate::handlers::v1::media::upload_image_handler;
use crate::middleware::http::MAX_IMAGE_UPLOAD_BODY_BYTES;
use crate::state::AppState;

/// Registers `POST /images` with Axum's 2 MiB default disabled and a `6 MiB` limit.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/images", post(upload_image_handler))
        .layer(DefaultBodyLimit::disable())
        .layer(RequestBodyLimitLayer::new(MAX_IMAGE_UPLOAD_BODY_BYTES))
}

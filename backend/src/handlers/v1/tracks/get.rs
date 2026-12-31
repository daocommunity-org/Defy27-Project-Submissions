//! Handler for public `GET /api/v1/tracks/{track_id}`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::tracks::get_track;
use crate::state::AppState;

/// Returns a single track with its optional sponsor summary and ordered prizes.
pub async fn get_track_handler(
    State(state): State<AppState>,
    ValidatedPath(track_id): ValidatedPath<Uuid>,
) -> AppResult<impl IntoResponse> {
    let dto = get_track(&state, track_id).await?;
    Ok((StatusCode::OK, Json(dto)))
}

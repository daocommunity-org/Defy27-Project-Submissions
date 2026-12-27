//! Handler for public `GET /api/v1/tracks`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::tracks::ListTracksQuery;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::services::v1::tracks::list_tracks;
use crate::state::AppState;

/// Returns paginated tracks with optional sponsor summaries and ordered prizes.
pub async fn list_tracks_handler(
    State(state): State<AppState>,
    ValidatedQuery(query): ValidatedQuery<ListTracksQuery>,
) -> AppResult<impl IntoResponse> {
    let body = list_tracks(&state, query).await?;
    Ok((StatusCode::OK, Json(body)))
}

//! Handler for `POST /api/v1/admin/tracks/{track_id}/prizes`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::tracks::CreateTrackPrizeRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::services::v1::admin::tracks::create_track_prize;
use crate::state::AppState;

/// Adds a prize tier under a track (root `ADMIN` only).
pub async fn create_track_prize_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(track_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<CreateTrackPrizeRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = create_track_prize(&state, &auth, track_id, req).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

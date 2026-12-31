//! Handler for `PATCH /api/v1/admin/tracks/{track_id}/prizes/{prize_id}`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::tracks::UpdateTrackPrizeRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::services::v1::admin::tracks::update_track_prize;
use crate::state::AppState;

/// Updates a prize tier scoped to `(track_id, prize_id)` (root `ADMIN` only).
pub async fn update_track_prize_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath((track_id, prize_id)): ValidatedPath<(Uuid, Uuid)>,
    ValidatedJson(req): ValidatedJson<UpdateTrackPrizeRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = update_track_prize(&state, &auth, track_id, prize_id, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}

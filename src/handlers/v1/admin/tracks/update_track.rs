//! Handler for `PATCH /api/v1/admin/tracks/{track_id}`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::tracks::UpdateTrackRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::services::v1::admin::tracks::update_track;
use crate::state::AppState;

/// Updates an existing track (root `ADMIN` only).
pub async fn update_track_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(track_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<UpdateTrackRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = update_track(&state, &auth, track_id, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}

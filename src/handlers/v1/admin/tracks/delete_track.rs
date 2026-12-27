//! Handler for `DELETE /api/v1/admin/tracks/{track_id}`.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::admin::tracks::delete_track;
use crate::state::AppState;

/// Deletes a track and cascades its prizes (root `ADMIN` only).
pub async fn delete_track_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(track_id): ValidatedPath<Uuid>,
) -> AppResult<impl IntoResponse> {
    delete_track(&state, &auth, track_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

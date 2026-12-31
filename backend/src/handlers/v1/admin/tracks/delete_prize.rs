//! Handler for `DELETE /api/v1/admin/tracks/{track_id}/prizes/{prize_id}`.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::admin::tracks::delete_track_prize;
use crate::state::AppState;

/// Deletes a prize tier scoped to `(track_id, prize_id)` (root `ADMIN` only).
pub async fn delete_track_prize_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath((track_id, prize_id)): ValidatedPath<(Uuid, Uuid)>,
) -> AppResult<impl IntoResponse> {
    delete_track_prize(&state, &auth, track_id, prize_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

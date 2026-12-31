//! Handler for `POST /api/v1/admin/tracks`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::tracks::CreateTrackRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::admin::tracks::create_track;
use crate::state::AppState;

/// Creates a new `MAIN` or `SPONSOR` track (root `ADMIN` only).
pub async fn create_track_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<CreateTrackRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = create_track(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

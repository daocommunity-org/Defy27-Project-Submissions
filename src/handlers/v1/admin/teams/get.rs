//! Handler for `GET /api/v1/admin/teams/{team_id}`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::admin::teams::get_admin_team;
use crate::state::AppState;

/// Fetches full details for a single team (`OC`/`ADMIN`).
pub async fn get_admin_team_handler(
    State(state): State<AppState>,
    ValidatedPath(team_id): ValidatedPath<Uuid>,
) -> AppResult<impl IntoResponse> {
    let dto = get_admin_team(&state, team_id).await?;
    Ok((StatusCode::OK, Json(dto)))
}

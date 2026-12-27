//! Handler for `PATCH /api/v1/teams/{team_id}`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::teams::UpdateTeamRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::services::v1::teams::update_team;
use crate::state::AppState;

/// Leader-only update to rename a team, rotate join code, and/or transfer leadership.
pub async fn update_team_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(team_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<UpdateTeamRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = update_team(&state, &auth, team_id, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}

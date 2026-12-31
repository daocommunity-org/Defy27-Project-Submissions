//! Handler for `DELETE /api/v1/teams/{team_id}`.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::teams::disband_team;
use crate::state::AppState;

/// Disbands a team (team leader only).
pub async fn disband_team_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(team_id): ValidatedPath<Uuid>,
) -> AppResult<impl IntoResponse> {
    disband_team(&state, &auth, team_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

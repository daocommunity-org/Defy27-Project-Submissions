//! Handler for `DELETE /api/v1/teams/{team_id}/members/{user_id}`.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::teams::remove_team_member;
use crate::state::AppState;

/// Allows a team leader to remove another member from their team.
pub async fn remove_team_member_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath((team_id, user_id)): ValidatedPath<(Uuid, Uuid)>,
) -> AppResult<impl IntoResponse> {
    remove_team_member(&state, &auth, team_id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

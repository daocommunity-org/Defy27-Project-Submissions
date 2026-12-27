//! Handler for `POST /api/v1/teams/leave`.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::services::v1::teams::leave_team;
use crate::state::AppState;

/// Leaves the authenticated participant's current team (disbands if solo leader).
pub async fn leave_team_handler(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    leave_team(&state, &auth).await?;
    Ok(StatusCode::NO_CONTENT)
}

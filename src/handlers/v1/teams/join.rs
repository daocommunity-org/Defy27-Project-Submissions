//! Handler for `POST /api/v1/teams/join`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::teams::JoinTeamRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::teams::join_team;
use crate::state::AppState;

/// Joins an existing team via its join code.
pub async fn join_team_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<JoinTeamRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = join_team(&state, &auth, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}

//! Handler for `POST /api/v1/teams`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::teams::CreateTeamRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::teams::create_team;
use crate::state::AppState;

/// Creates a new team with the authenticated participant as leader.
pub async fn create_team_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<CreateTeamRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = create_team(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

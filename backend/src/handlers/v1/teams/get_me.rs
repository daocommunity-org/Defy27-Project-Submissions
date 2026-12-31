//! Handler for `GET /api/v1/teams/me`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::services::v1::teams::get_my_team;
use crate::state::AppState;

/// Returns the authenticated participant's current team (`joinCode` only for the leader).
pub async fn get_my_team_handler(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    let dto = get_my_team(&state, &auth).await?;
    Ok((StatusCode::OK, Json(dto)))
}

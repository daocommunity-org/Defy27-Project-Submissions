//! Handler for `GET /api/v1/projects/me`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::services::v1::projects::get_my_project;
use crate::state::AppState;

/// Returns the caller's team project and completion checklist (`PARTICIPANT`).
pub async fn get_my_project_handler(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    let dto = get_my_project(&state, &auth).await?;
    Ok((StatusCode::OK, Json(dto)))
}

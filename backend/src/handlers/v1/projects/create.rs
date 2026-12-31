//! Handler for `POST /api/v1/projects`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::projects::CreateProjectRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::projects::create_project;
use crate::state::AppState;

/// Creates the caller's team project draft (`PARTICIPANT` + team member + open event window).
pub async fn create_project_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<CreateProjectRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = create_project(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

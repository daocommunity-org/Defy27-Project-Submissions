//! Handler for `POST /api/v1/projects/me/submit`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::projects::SubmitProjectRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::projects::submit_my_project;
use crate::state::AppState;

/// Validates team size and all required fields, transitioning `DRAFT -> SUBMITTED`.
pub async fn submit_my_project_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<SubmitProjectRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = submit_my_project(&state, &auth, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}

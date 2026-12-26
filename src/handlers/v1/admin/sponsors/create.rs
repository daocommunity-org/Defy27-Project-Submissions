//! Create sponsor organization handler (`POST /api/v1/admin/sponsors`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::sponsors::CreateSponsorRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::admin::sponsors as sponsors_service;
use crate::state::AppState;

/// Creates a sponsor organization (`ADMIN` only, CSRF-protected).
pub async fn create_sponsor_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateSponsorRequest>,
) -> AppResult<impl IntoResponse> {
    let body = sponsors_service::create_sponsor(&state, &auth, payload).await?;
    Ok((StatusCode::CREATED, Json(body)))
}

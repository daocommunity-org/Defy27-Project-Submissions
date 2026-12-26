//! Get sponsor organization handler (`GET /api/v1/admin/sponsors/{sponsorId}`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::admin::sponsors as sponsors_service;
use crate::state::AppState;

/// Returns a single sponsor organization by UUID (`OC` and `ADMIN`).
pub async fn get_sponsor_handler(
    State(state): State<AppState>,
    ValidatedPath(sponsor_id): ValidatedPath<Uuid>,
) -> AppResult<impl IntoResponse> {
    let body = sponsors_service::get_sponsor(&state, sponsor_id).await?;
    Ok((StatusCode::OK, Json(body)))
}

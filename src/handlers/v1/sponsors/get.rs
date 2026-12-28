//! Handler for public `GET /api/v1/sponsors/{sponsor_id}`.

use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::dto::v1::sponsors::PublicSponsorDetailDto;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::sponsors::get_public_sponsor;
use crate::state::AppState;

/// Returns public details and sponsor-backed tracks for a single sponsor org.
pub async fn get_public_sponsor_handler(
    State(state): State<AppState>,
    ValidatedPath(sponsor_id): ValidatedPath<Uuid>,
) -> AppResult<Json<PublicSponsorDetailDto>> {
    let dto = get_public_sponsor(&state, sponsor_id).await?;
    Ok(Json(dto))
}

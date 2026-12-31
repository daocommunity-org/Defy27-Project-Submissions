//! Handler for `GET /api/v1/sponsor/stats`.

use axum::Json;
use axum::extract::State;

use crate::dto::v1::sponsor::SponsorStatsResponse;
use crate::errors::AppResult;
use crate::middleware::rbac::SponsorUser;
use crate::services::v1::sponsor::get_sponsor_stats;
use crate::state::AppState;

/// Returns submitted project totals and per-track feedback rating averages for the caller's sponsor org.
pub async fn get_sponsor_stats_handler(
    State(state): State<AppState>,
    sponsor: SponsorUser,
) -> AppResult<Json<SponsorStatsResponse>> {
    let response = get_sponsor_stats(&state, sponsor.sponsor_id).await?;
    Ok(Json(response))
}

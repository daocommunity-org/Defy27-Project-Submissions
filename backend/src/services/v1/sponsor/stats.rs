//! Sponsor analytics service (`GET /api/v1/sponsor/stats`).

use uuid::Uuid;

use crate::dto::v1::sponsor::{SponsorStatsResponse, SponsorTrackStatsDto};
use crate::errors::AppResult;
use crate::repositories::stats as stats_repo;
use crate::state::AppState;

/// Computes submitted project totals and per-track feedback rating averages strictly for `sponsor_id`.
pub async fn get_sponsor_stats(
    state: &AppState,
    sponsor_id: Uuid,
) -> AppResult<SponsorStatsResponse> {
    let overview = stats_repo::get_sponsor_overview_row(&state.db, sponsor_id).await?;
    let track_rows = stats_repo::get_sponsor_track_stats(&state.db, sponsor_id).await?;

    let tracks = track_rows
        .into_iter()
        .map(|row| SponsorTrackStatsDto {
            track_id: row.track_id,
            track_name: row.track_name,
            submitted_applicant_count: u64::try_from(row.submitted_applicant_count).unwrap_or(0),
            rated_count: u64::try_from(row.rated_count).unwrap_or(0),
            average_feedback_rating: row.average_feedback_rating,
        })
        .collect();

    Ok(SponsorStatsResponse {
        total_submitted_projects: u64::try_from(overview.total_submitted_projects).unwrap_or(0),
        applied_to_us_count: u64::try_from(overview.applied_to_us_count).unwrap_or(0),
        tracks,
    })
}

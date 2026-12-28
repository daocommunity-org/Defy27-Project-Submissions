//! Handler for `GET /api/v1/sponsor/projects/export`.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;

use crate::dto::v1::sponsor::ExportSponsorProjectsQuery;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::middleware::rbac::SponsorUser;
use crate::services::v1::sponsor::export_sponsor_projects_csv;
use crate::state::AppState;

/// Downloads a formula-safe CSV of submitted projects with caller-org-only applications/feedback.
pub async fn export_sponsor_projects_handler(
    State(state): State<AppState>,
    sponsor: SponsorUser,
    ValidatedQuery(query): ValidatedQuery<ExportSponsorProjectsQuery>,
) -> AppResult<impl IntoResponse> {
    let csv = export_sponsor_projects_csv(&state, sponsor.sponsor_id, query).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"sponsor-projects.csv\"",
            ),
        ],
        csv,
    ))
}

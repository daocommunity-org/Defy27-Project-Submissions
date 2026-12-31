//! Handler for `GET /api/v1/sponsor/projects/export`.

use axum::extract::State;
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::response::IntoResponse;

use crate::dto::v1::sponsor::ExportSponsorProjectsQuery;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::middleware::rbac::SponsorUser;
use crate::services::v1::sponsor::export_sponsor_projects_csv;
use crate::state::AppState;

const X_EXPORT_TRUNCATED: HeaderName = HeaderName::from_static("x-export-truncated");

/// Downloads a formula-safe CSV of submitted projects with caller-org-only applications/feedback.
pub async fn export_sponsor_projects_handler(
    State(state): State<AppState>,
    sponsor: SponsorUser,
    ValidatedQuery(query): ValidatedQuery<ExportSponsorProjectsQuery>,
) -> AppResult<impl IntoResponse> {
    let (csv, truncated) = export_sponsor_projects_csv(&state, sponsor.sponsor_id, query).await?;
    let truncated_val = HeaderValue::from_static(if truncated { "true" } else { "false" });
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"sponsor-projects.csv\""),
            ),
            (X_EXPORT_TRUNCATED, truncated_val),
        ],
        csv,
    ))
}

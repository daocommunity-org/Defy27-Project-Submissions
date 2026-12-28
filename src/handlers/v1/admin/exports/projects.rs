//! Handler for `GET /api/v1/admin/exports/projects`.

use axum::extract::State;
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::response::IntoResponse;

use crate::dto::v1::admin::exports::ExportProjectsQuery;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::middleware::rbac::OcOrAdminUser;
use crate::services::v1::admin::exports::export_projects_csv;
use crate::state::AppState;

const X_EXPORT_TRUNCATED: HeaderName = HeaderName::from_static("x-export-truncated");

/// Downloads a formula-safe CSV of all projects across all statuses (`OC` / `ADMIN`).
pub async fn export_projects_handler(
    State(state): State<AppState>,
    _actor: OcOrAdminUser,
    ValidatedQuery(query): ValidatedQuery<ExportProjectsQuery>,
) -> AppResult<impl IntoResponse> {
    let (csv, truncated) = export_projects_csv(&state, query).await?;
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
                HeaderValue::from_static("attachment; filename=\"projects.csv\""),
            ),
            (X_EXPORT_TRUNCATED, truncated_val),
        ],
        csv,
    ))
}

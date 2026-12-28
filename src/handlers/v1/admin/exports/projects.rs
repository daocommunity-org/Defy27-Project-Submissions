//! Handler for `GET /api/v1/admin/exports/projects`.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;

use crate::dto::v1::admin::exports::ExportProjectsQuery;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::middleware::rbac::OcOrAdminUser;
use crate::services::v1::admin::exports::export_projects_csv;
use crate::state::AppState;

/// Downloads a formula-safe CSV of all projects across all statuses (`OC` / `ADMIN`).
pub async fn export_projects_handler(
    State(state): State<AppState>,
    _actor: OcOrAdminUser,
    ValidatedQuery(query): ValidatedQuery<ExportProjectsQuery>,
) -> AppResult<impl IntoResponse> {
    let csv = export_projects_csv(&state, query).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"projects.csv\"",
            ),
        ],
        csv,
    ))
}

//! Handler for `GET /api/v1/admin/exports/teams`.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;

use crate::dto::v1::admin::exports::ExportTeamsQuery;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::middleware::rbac::OcOrAdminUser;
use crate::services::v1::admin::exports::export_teams_csv;
use crate::state::AppState;

/// Downloads a formula-safe CSV of all teams, members, emails, and size validity (`OC` / `ADMIN`).
pub async fn export_teams_handler(
    State(state): State<AppState>,
    _actor: OcOrAdminUser,
    ValidatedQuery(query): ValidatedQuery<ExportTeamsQuery>,
) -> AppResult<impl IntoResponse> {
    let csv = export_teams_csv(&state, query).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"teams.csv\"",
            ),
        ],
        csv,
    ))
}

//! Handler for `GET /api/v1/admin/projects`.

use axum::Json;
use axum::extract::State;

use crate::dto::v1::admin::projects::{ListAdminProjectsQuery, ListAdminProjectsResponse};
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::middleware::rbac::OcOrAdminUser;
use crate::services::v1::admin::projects::list_admin_projects;
use crate::state::AppState;

/// Lists all projects across all statuses for `OC` and root `ADMIN`.
pub async fn list_admin_projects_handler(
    State(state): State<AppState>,
    _actor: OcOrAdminUser,
    ValidatedQuery(query): ValidatedQuery<ListAdminProjectsQuery>,
) -> AppResult<Json<ListAdminProjectsResponse>> {
    let response = list_admin_projects(&state, query).await?;
    Ok(Json(response))
}

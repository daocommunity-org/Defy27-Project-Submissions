//! Handler for `GET /api/v1/sponsor/projects`.

use axum::Json;
use axum::extract::State;

use crate::dto::v1::sponsor::{ListSponsorProjectsQuery, ListSponsorProjectsResponse};
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::middleware::rbac::SponsorUser;
use crate::services::v1::sponsor::list_sponsor_projects;
use crate::state::AppState;

/// Lists all submitted projects with applications scoped strictly to the caller's sponsor org.
pub async fn list_sponsor_projects_handler(
    State(state): State<AppState>,
    sponsor: SponsorUser,
    ValidatedQuery(query): ValidatedQuery<ListSponsorProjectsQuery>,
) -> AppResult<Json<ListSponsorProjectsResponse>> {
    let response = list_sponsor_projects(&state, sponsor.sponsor_id, query).await?;
    Ok(Json(response))
}

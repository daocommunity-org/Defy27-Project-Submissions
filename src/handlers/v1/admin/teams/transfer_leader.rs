//! Handler for `POST /api/v1/admin/teams/{team_id}/transfer-leader`.

use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::dto::v1::admin::teams::{AdminTeamDto, AdminTransferLeaderRequest};
use crate::errors::AppResult;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::middleware::rbac::AdminUser;
use crate::services::v1::admin::teams::admin_transfer_team_leader;
use crate::state::AppState;

/// Emergency leadership transfer for a team (root `ADMIN` only).
pub async fn admin_transfer_team_leader_handler(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    ValidatedPath(team_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<AdminTransferLeaderRequest>,
) -> AppResult<Json<AdminTeamDto>> {
    let dto = admin_transfer_team_leader(&state, &auth, team_id, req).await?;
    Ok(Json(dto))
}

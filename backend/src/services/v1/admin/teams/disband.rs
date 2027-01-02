//! Emergency root `ADMIN` team force-disband service.

use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::common::ReasonRequest;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::storage::delete_unreferenced_urls;
use crate::services::v1::projects::collect_all_project_media_urls;
use crate::state::AppState;
use crate::utils::validation::validate_reason;

/// Force-disbands a team (cascading memberships, project, sponsor apps, and awards) with an audited reason.
pub async fn admin_disband_team(
    state: &AppState,
    auth: &AuthContext,
    team_id: Uuid,
    req: ReasonRequest,
) -> AppResult<()> {
    let reason = validate_reason(&req.reason)?;
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let team = teams_repo::find_team_by_id_for_update(&txn, team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    let member_count = teams_repo::count_team_members(&txn, team.id).await?;
    let project = projects_repo::find_project_by_team_id_for_update(&txn, team.id).await?;
    let old_media_urls = project
        .as_ref()
        .map(collect_all_project_media_urls)
        .unwrap_or_default();
    let team_name = team.name.clone();
    let leader_id = team.leader_id;

    teams_repo::delete_team(&txn, team.id).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "ADMIN_TEAM_DISBANDED",
        "team",
        Some(team_id),
        Some(reason),
        json!({
            "teamName": team_name,
            "leaderId": leader_id,
            "memberCount": member_count,
            "hadProject": project.is_some(),
            "projectStatus": project.as_ref().map(|p| p.status),
        }),
    )
    .await?;

    txn.commit().await?;
    if !old_media_urls.is_empty() {
        delete_unreferenced_urls(state, old_media_urls, &[]).await;
    }
    Ok(())
}

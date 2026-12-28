//! Live organizer dashboard stats service (`GET /api/v1/admin/stats`).

use crate::dto::v1::admin::stats::{
    AdminStatsResponse, AllowlistStatsDto, ProjectStatsDto, RoleAllowlistStatsDto, TeamStatsDto,
    TrackProjectCountDto,
};
use crate::errors::AppResult;
use crate::models::enums::PlatformRole;
use crate::repositories::event as event_repo;
use crate::repositories::stats as stats_repo;
use crate::state::AppState;

const DEFAULT_MIN_TEAM_SIZE: i32 = 4;
const DEFAULT_MAX_TEAM_SIZE: i32 = 6;

/// Returns role-scoped allowlist counts, team compliance counts, and project/award/track stats.
///
/// For `OC` callers, `allowlist.oc` is omitted and `OC` entries are excluded from totals.
pub async fn get_admin_stats(
    state: &AppState,
    actor_role: PlatformRole,
) -> AppResult<AdminStatsResponse> {
    let is_admin = actor_role == PlatformRole::Admin;
    let allowlist_rows = stats_repo::get_allowlist_role_counts(&state.db, is_admin).await?;

    let mut participant = RoleAllowlistStatsDto::default();
    let mut sponsor = RoleAllowlistStatsDto::default();
    let mut oc = RoleAllowlistStatsDto::default();

    for row in allowlist_rows {
        let dto = RoleAllowlistStatsDto {
            active: u64::try_from(row.active_count).unwrap_or(0),
            revoked: u64::try_from(row.revoked_count).unwrap_or(0),
            registered: u64::try_from(row.registered_active_count).unwrap_or(0),
        };
        match row.role {
            PlatformRole::Participant => participant = dto,
            PlatformRole::Sponsor => sponsor = dto,
            PlatformRole::Oc => oc = dto,
            PlatformRole::Admin => {}
        }
    }

    let total_active = participant.active + sponsor.active + if is_admin { oc.active } else { 0 };
    let total_revoked =
        participant.revoked + sponsor.revoked + if is_admin { oc.revoked } else { 0 };
    let total_registered =
        participant.registered + sponsor.registered + if is_admin { oc.registered } else { 0 };

    let allowlist = AllowlistStatsDto {
        total_active,
        total_revoked,
        total_registered,
        participant,
        sponsor,
        oc: is_admin.then_some(oc),
    };

    let (min_team_size, max_team_size) = match event_repo::find_event_settings(&state.db).await? {
        Some(s) => (s.min_team_size, s.max_team_size),
        None => (DEFAULT_MIN_TEAM_SIZE, DEFAULT_MAX_TEAM_SIZE),
    };
    let team_row = stats_repo::get_team_stats_row(&state.db, min_team_size, max_team_size).await?;
    let teams = TeamStatsDto {
        total_teams: u64::try_from(team_row.total_teams).unwrap_or(0),
        valid_size_teams: u64::try_from(team_row.valid_size_teams).unwrap_or(0),
        invalid_size_teams: u64::try_from(team_row.invalid_size_teams).unwrap_or(0),
        total_members: u64::try_from(team_row.total_members).unwrap_or(0),
        min_team_size,
        max_team_size,
    };

    let project_row = stats_repo::get_project_counts_row(&state.db).await?;
    let track_rows = stats_repo::get_track_project_counts(&state.db).await?;
    let by_track = track_rows
        .into_iter()
        .map(|row| TrackProjectCountDto {
            track_id: row.track_id,
            track_name: row.track_name,
            track_kind: row.track_kind,
            submitted_count: u64::try_from(row.project_count).unwrap_or(0),
        })
        .collect();

    let projects = ProjectStatsDto {
        draft: u64::try_from(project_row.draft_count).unwrap_or(0),
        submitted: u64::try_from(project_row.submitted_count).unwrap_or(0),
        disqualified: u64::try_from(project_row.disqualified_count).unwrap_or(0),
        total_awards: u64::try_from(project_row.total_awards).unwrap_or(0),
        by_track,
    };

    Ok(AdminStatsResponse {
        allowlist,
        teams,
        projects,
    })
}

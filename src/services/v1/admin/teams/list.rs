//! Paginated, filterable full team listing service for `OC` and root `ADMIN`.

use std::collections::HashMap;

use uuid::Uuid;

use crate::dto::v1::admin::teams::{AdminTeamDto, ListAdminTeamsQuery, ListAdminTeamsResponse};
use crate::dto::v1::common::PaginationDto;
use crate::errors::{AppError, AppResult, FieldError};
use crate::models::{team_members, users};
use crate::repositories::event as event_repo;
use crate::repositories::teams::{self as teams_repo, AdminTeamFilter};
use crate::services::v1::teams::map_team_members;
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

const DEFAULT_MIN_TEAM_SIZE: i32 = 4;
const DEFAULT_MAX_TEAM_SIZE: i32 = 6;

/// Returns a paginated list of all teams with join codes, full member profiles,
/// size-validity state, and audit columns for `OC` and root `ADMIN`.
pub async fn list_admin_teams(
    state: &AppState,
    query: ListAdminTeamsQuery,
) -> AppResult<ListAdminTeamsResponse> {
    validate_pagination(query.page, query.limit)?;

    if query.q.as_deref().is_some_and(|q| q.contains('\0')) {
        return Err(AppError::ValidationFailed {
            message: "Invalid search query".to_string(),
            fields: vec![FieldError {
                path: "q".to_string(),
                code: "invalid_char".to_string(),
                message: "Must not contain NUL bytes".to_string(),
            }],
        });
    }

    if let (Some(min_m), Some(max_m)) = (query.min_members, query.max_members)
        && min_m > max_m
    {
        return Err(AppError::ValidationFailed {
            message: "Invalid member count range".to_string(),
            fields: vec![FieldError {
                path: "maxMembers".to_string(),
                code: "range".to_string(),
                message: "Must be greater than or equal to minMembers".to_string(),
            }],
        });
    }

    let (event_min_size, event_max_size) = match event_repo::find_event_settings(&state.db).await? {
        Some(s) => (s.min_team_size, s.max_team_size),
        None => (DEFAULT_MIN_TEAM_SIZE, DEFAULT_MAX_TEAM_SIZE),
    };

    let filter = AdminTeamFilter {
        q: query.q,
        min_members: query.min_members,
        max_members: query.max_members,
        valid_size: query.valid_size,
        event_min_size,
        event_max_size,
        page: query.page,
        limit: query.limit,
    };

    let (team_rows, total) = teams_repo::list_admin_teams(&state.db, &filter).await?;
    let team_ids: Vec<Uuid> = team_rows.iter().map(|t| t.id).collect();
    let member_pairs = teams_repo::list_team_members_with_users(&state.db, &team_ids).await?;

    let mut grouped: HashMap<Uuid, Vec<(team_members::Model, users::Model)>> =
        HashMap::with_capacity(team_rows.len());
    for (m, u) in member_pairs {
        grouped.entry(m.team_id).or_default().push((m, u));
    }

    let items = team_rows
        .into_iter()
        .map(|team| {
            let pairs = grouped.remove(&team.id).unwrap_or_default();
            let members = map_team_members(team.leader_id, pairs);
            let member_count = members.len() as u64;
            let meets_min_size = member_count >= u64::try_from(event_min_size).unwrap_or(0)
                && member_count <= u64::try_from(event_max_size).unwrap_or(u64::MAX);

            AdminTeamDto {
                id: team.id,
                name: team.name,
                join_code: team.join_code,
                leader_id: team.leader_id,
                member_count,
                min_team_size: event_min_size,
                max_team_size: event_max_size,
                meets_min_size,
                members,
                created_at: team.created_at,
                created_by: team.created_by,
                updated_at: team.updated_at,
                updated_by: team.updated_by,
            }
        })
        .collect();

    Ok(ListAdminTeamsResponse {
        items,
        pagination: PaginationDto::new(query.page, query.limit, total),
    })
}

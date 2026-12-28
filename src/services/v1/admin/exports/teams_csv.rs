//! Formula-safe CSV export service for all teams (`GET /api/v1/admin/exports/teams`).

use std::collections::HashMap;

use sea_orm::{AccessMode, IsolationLevel, TransactionTrait};
use uuid::Uuid;

use crate::dto::v1::admin::exports::ExportTeamsQuery;
use crate::errors::{AppError, AppResult, FieldError};
use crate::models::{team_members, users};
use crate::repositories::event as event_repo;
use crate::repositories::teams::{self as teams_repo, AdminTeamFilter};
use crate::services::v1::teams::map_team_members;
use crate::state::AppState;
use crate::utils::csv::push_csv_row;

const DEFAULT_MIN_TEAM_SIZE: i32 = 4;
const DEFAULT_MAX_TEAM_SIZE: i32 = 6;
const EXPORT_BATCH_SIZE: u64 = 500;
const MAX_EXPORT_ROWS: u64 = 10_000;
const MAX_EXPORT_BYTES: usize = 16 * 1024 * 1024;

/// Exports matching teams (with members, emails, join codes, and size validity) as formula-safe CSV
/// inside a read-only `REPEATABLE READ` snapshot. Returns `(csv_body, truncated)`.
pub async fn export_teams_csv(
    state: &AppState,
    query: ExportTeamsQuery,
) -> AppResult<(String, bool)> {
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

    let txn = state
        .db
        .begin_with_config(
            Some(IsolationLevel::RepeatableRead),
            Some(AccessMode::ReadOnly),
        )
        .await?;

    let (event_min_size, event_max_size) = match event_repo::find_event_settings(&txn).await? {
        Some(s) => (s.min_team_size, s.max_team_size),
        None => (DEFAULT_MIN_TEAM_SIZE, DEFAULT_MAX_TEAM_SIZE),
    };
    let min_size_str = event_min_size.to_string();
    let max_size_str = event_max_size.to_string();

    let mut csv = String::new();
    push_csv_row(
        &mut csv,
        &[
            "team_id",
            "team_name",
            "join_code",
            "member_count",
            "min_team_size",
            "max_team_size",
            "meets_min_size",
            "leader_name",
            "leader_email",
            "member_names",
            "member_emails",
            "created_at",
            "updated_at",
        ],
    );

    let mut page = 1u64;
    let mut exported = 0u64;
    let mut truncated = false;

    loop {
        if exported >= MAX_EXPORT_ROWS || csv.len() >= MAX_EXPORT_BYTES {
            truncated = true;
            break;
        }
        let filter = AdminTeamFilter {
            q: query.q.clone(),
            min_members: query.min_members,
            max_members: query.max_members,
            valid_size: query.valid_size,
            event_min_size,
            event_max_size,
            page,
            limit: EXPORT_BATCH_SIZE,
        };

        let (team_rows, total) = teams_repo::list_admin_teams(&txn, &filter).await?;
        if team_rows.is_empty() {
            break;
        }

        let team_ids: Vec<Uuid> = team_rows.iter().map(|t| t.id).collect();
        let member_pairs = teams_repo::list_team_members_with_users(&txn, &team_ids).await?;
        let mut grouped: HashMap<Uuid, Vec<(team_members::Model, users::Model)>> =
            HashMap::with_capacity(team_rows.len());
        for (m, u) in member_pairs {
            grouped.entry(m.team_id).or_default().push((m, u));
        }

        for team in team_rows {
            if exported >= MAX_EXPORT_ROWS || csv.len() >= MAX_EXPORT_BYTES {
                truncated = true;
                break;
            }
            let pairs = grouped.remove(&team.id).unwrap_or_default();
            let members = map_team_members(team.leader_id, pairs);
            let member_count = members.len() as u64;
            let meets_min_size = member_count >= u64::try_from(event_min_size).unwrap_or(0)
                && member_count <= u64::try_from(event_max_size).unwrap_or(u64::MAX);

            let leader = members.iter().find(|m| m.is_leader);
            let leader_name = leader.map(|m| m.display_name.as_str()).unwrap_or("");
            let leader_email = leader.map(|m| m.email.as_str()).unwrap_or("");
            let member_names = members
                .iter()
                .map(|m| m.display_name.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            let member_emails = members
                .iter()
                .map(|m| m.email.as_str())
                .collect::<Vec<_>>()
                .join("; ");

            let team_id_str = team.id.to_string();
            let member_count_str = member_count.to_string();
            let meets_str = if meets_min_size { "true" } else { "false" };
            let created_at = team.created_at.to_rfc3339();
            let updated_at = team.updated_at.to_rfc3339();

            push_csv_row(
                &mut csv,
                &[
                    &team_id_str,
                    &team.name,
                    &team.join_code,
                    &member_count_str,
                    &min_size_str,
                    &max_size_str,
                    meets_str,
                    leader_name,
                    leader_email,
                    &member_names,
                    &member_emails,
                    &created_at,
                    &updated_at,
                ],
            );
            exported += 1;
        }

        if truncated || page.saturating_mul(EXPORT_BATCH_SIZE) >= total {
            break;
        }
        page += 1;
    }

    txn.commit().await?;
    Ok((csv, truncated))
}

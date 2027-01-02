//! Formula-safe CSV export service for all projects (`GET /api/v1/admin/exports/projects`).

use std::collections::HashMap;

use sea_orm::{AccessMode, IsolationLevel, TransactionTrait};
use uuid::Uuid;

use crate::dto::v1::admin::exports::ExportProjectsQuery;
use crate::errors::AppResult;
use crate::repositories::projects::{self as projects_repo, ProjectListFilter};
use crate::repositories::teams as teams_repo;
use crate::services::v1::projects::{
    apply_submitted_snapshot, load_awards_by_project_ids, load_track_summaries_by_ids,
    reject_nul_in_project_filters,
};
use crate::state::AppState;
use crate::utils::csv::push_csv_row;

const EXPORT_BATCH_SIZE: u64 = 500;
const MAX_EXPORT_ROWS: u64 = 10_000;
const MAX_EXPORT_BYTES: usize = 16 * 1024 * 1024;

/// Exports matching projects across all statuses (with tracks, links, awards, and status) as formula-safe CSV
/// inside a read-only `REPEATABLE READ` snapshot. Returns `(csv_body, truncated)`.
pub async fn export_projects_csv(
    state: &AppState,
    query: ExportProjectsQuery,
) -> AppResult<(String, bool)> {
    reject_nul_in_project_filters(query.q.as_deref(), query.chain.as_deref())?;

    let txn = state
        .db
        .begin_with_config(
            Some(IsolationLevel::RepeatableRead),
            Some(AccessMode::ReadOnly),
        )
        .await?;

    let mut csv = String::new();
    push_csv_row(
        &mut csv,
        &[
            "project_id",
            "slug",
            "status",
            "team_id",
            "team_name",
            "name",
            "tagline",
            "main_track",
            "chains",
            "source_code_url",
            "live_demo_url",
            "pitch_deck_url",
            "demo_video_url",
            "sponsor_application_count",
            "awards",
            "submitted_at",
            "disqualified_at",
            "disqualification_reason",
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
        let filter = ProjectListFilter {
            status: query.status,
            main_track_id: query.main_track_id,
            sponsor_track_id: query.sponsor_track_id,
            awarded_track_id: None,
            applied_to_sponsor_id: None,
            chain: query.chain.clone(),
            has_awards: query.has_awards,
            q: query.q.clone(),
            page,
            limit: EXPORT_BATCH_SIZE,
        };

        let (rows, total) = projects_repo::list_projects(&txn, &filter).await?;
        let rows: Vec<_> = rows.into_iter().map(apply_submitted_snapshot).collect();
        if rows.is_empty() {
            break;
        }

        let project_ids: Vec<Uuid> = rows.iter().map(|p| p.id).collect();
        let team_ids: Vec<Uuid> = rows.iter().map(|p| p.team_id).collect();
        let main_track_ids: Vec<Uuid> = rows.iter().filter_map(|p| p.main_track_id).collect();

        let teams = teams_repo::list_teams_by_ids(&txn, &team_ids).await?;
        let team_names: HashMap<Uuid, String> = teams.into_iter().map(|t| (t.id, t.name)).collect();
        let track_map = load_track_summaries_by_ids(&txn, &main_track_ids).await?;
        let sponsor_app_counts =
            projects_repo::count_sponsor_apps_by_project_ids(&txn, &project_ids).await?;
        let mut awards_map = load_awards_by_project_ids(&txn, &project_ids).await?;

        for project in rows {
            if exported >= MAX_EXPORT_ROWS || csv.len() >= MAX_EXPORT_BYTES {
                truncated = true;
                break;
            }
            let id_str = project.id.to_string();
            let status_str = serde_json::to_value(project.status)
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            let team_id_str = project.team_id.to_string();
            let team_name = team_names
                .get(&project.team_id)
                .map(String::as_str)
                .unwrap_or("");
            let main_track = project
                .main_track_id
                .and_then(|tid| track_map.get(&tid))
                .map(|t| t.name.as_str())
                .unwrap_or("");
            let chains: Vec<String> = serde_json::from_value(project.chains).unwrap_or_default();
            let chains_str = chains.join("; ");
            let app_count_str = sponsor_app_counts
                .get(&project.id)
                .copied()
                .unwrap_or(0)
                .to_string();
            let awards_str = awards_map
                .remove(&project.id)
                .unwrap_or_default()
                .into_iter()
                .map(|a| format!("{} - {} ({})", a.track_name, a.prize_name, a.prize))
                .collect::<Vec<_>>()
                .join("; ");

            let submitted_at = project
                .submitted_at
                .map(|t| t.to_rfc3339())
                .unwrap_or_default();
            let disqualified_at = project
                .disqualified_at
                .map(|t| t.to_rfc3339())
                .unwrap_or_default();
            let created_at = project.created_at.to_rfc3339();
            let updated_at = project.updated_at.to_rfc3339();

            push_csv_row(
                &mut csv,
                &[
                    &id_str,
                    &project.slug,
                    &status_str,
                    &team_id_str,
                    team_name,
                    project.name.as_deref().unwrap_or(""),
                    project.tagline.as_deref().unwrap_or(""),
                    main_track,
                    &chains_str,
                    project.source_code_url.as_deref().unwrap_or(""),
                    project.live_demo_url.as_deref().unwrap_or(""),
                    project.pitch_deck_url.as_deref().unwrap_or(""),
                    project.demo_video_url.as_deref().unwrap_or(""),
                    &app_count_str,
                    &awards_str,
                    &submitted_at,
                    &disqualified_at,
                    project.disqualification_reason.as_deref().unwrap_or(""),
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

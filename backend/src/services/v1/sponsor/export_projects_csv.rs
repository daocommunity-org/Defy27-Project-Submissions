//! Formula-safe CSV export service for the Sponsor Portal (`GET /api/v1/sponsor/projects/export`).

use std::collections::HashMap;

use sea_orm::{AccessMode, IsolationLevel, TransactionTrait};
use uuid::Uuid;

use crate::dto::v1::sponsor::ExportSponsorProjectsQuery;
use crate::errors::{AppError, AppResult};
use crate::models::enums::{ProjectStatus, TrackKind};
use crate::repositories::projects::{self as projects_repo, ProjectListFilter};
use crate::repositories::teams as teams_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::v1::projects::{
    apply_submitted_snapshot, load_awards_by_project_ids,
    load_enriched_sponsor_apps_by_project_ids, load_track_summaries_by_ids,
    reject_nul_in_project_filters,
};
use crate::state::AppState;
use crate::utils::csv::push_csv_row;

const EXPORT_BATCH_SIZE: u64 = 500;
const MAX_EXPORT_ROWS: u64 = 10_000;
const MAX_EXPORT_BYTES: usize = 16 * 1024 * 1024;

/// Exports all matching `SUBMITTED` projects to CSV inside a read-only `REPEATABLE READ` snapshot,
/// with `mySponsorApplications` strictly scoped in SQL to `sponsor_id`.
///
/// Returns `(csv_body, truncated)`. Multi-track columns prefix each value with its track name
/// so entries never misalign when optional fields are absent.
pub async fn export_sponsor_projects_csv(
    state: &AppState,
    sponsor_id: Uuid,
    query: ExportSponsorProjectsQuery,
) -> AppResult<(String, bool)> {
    reject_nul_in_project_filters(query.q.as_deref(), query.chain.as_deref())?;

    let txn = state
        .db
        .begin_with_config(
            Some(IsolationLevel::RepeatableRead),
            Some(AccessMode::ReadOnly),
        )
        .await?;

    if let Some(track_id) = query.track_id {
        let track = tracks_repo::find_track_by_id(&txn, track_id)
            .await?
            .ok_or_else(|| AppError::Forbidden("track is not owned by your sponsor org".into()))?;
        if track.kind != TrackKind::Sponsor || track.sponsor_id != Some(sponsor_id) {
            return Err(AppError::Forbidden(
                "track is not owned by your sponsor org".into(),
            ));
        }
    }

    let mut csv = String::new();
    push_csv_row(
        &mut csv,
        &[
            "project_id",
            "slug",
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
            "applied_to_us",
            "my_applied_tracks",
            "my_integration_explanations",
            "my_code_reference_urls",
            "my_feedback_ratings",
            "my_feedback_comments",
            "awards",
            "submitted_at",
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
            status: Some(ProjectStatus::Submitted),
            main_track_id: query.main_track_id,
            sponsor_track_id: query.track_id,
            awarded_track_id: None,
            applied_to_sponsor_id: query.applied_to_us.map(|v| (sponsor_id, v)),
            chain: query.chain.clone(),
            has_awards: None,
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
        let mut awards_map = load_awards_by_project_ids(&txn, &project_ids).await?;
        let mut my_apps_map =
            load_enriched_sponsor_apps_by_project_ids(&txn, &project_ids, Some(sponsor_id)).await?;

        for project in rows {
            if exported >= MAX_EXPORT_ROWS || csv.len() >= MAX_EXPORT_BYTES {
                truncated = true;
                break;
            }
            let id_str = project.id.to_string();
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

            let my_apps = my_apps_map.remove(&project.id).unwrap_or_default();
            let applied_to_us = if my_apps.is_empty() { "false" } else { "true" };
            let my_tracks = my_apps
                .iter()
                .map(|a| a.track_name.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            let my_explanations = my_apps
                .iter()
                .map(|a| {
                    format!(
                        "{}: {}",
                        a.track_name,
                        a.integration_explanation.as_deref().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            let my_code_urls = my_apps
                .iter()
                .map(|a| format!("{}: {}", a.track_name, a.code_reference_urls.join("; ")))
                .collect::<Vec<_>>()
                .join(" | ");
            let my_ratings = my_apps
                .iter()
                .map(|a| {
                    format!(
                        "{}: {}",
                        a.track_name,
                        a.feedback_rating.map(|r| r.to_string()).unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            let my_comments = my_apps
                .iter()
                .map(|a| {
                    format!(
                        "{}: {}",
                        a.track_name,
                        a.feedback_comment.as_deref().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");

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
            let updated_at = project.updated_at.to_rfc3339();

            push_csv_row(
                &mut csv,
                &[
                    &id_str,
                    &project.slug,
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
                    applied_to_us,
                    &my_tracks,
                    &my_explanations,
                    &my_code_urls,
                    &my_ratings,
                    &my_comments,
                    &awards_str,
                    &submitted_at,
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

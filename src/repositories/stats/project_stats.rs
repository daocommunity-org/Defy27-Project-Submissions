//! SQL aggregate queries for project status counts, award totals, and per-track submitted counts.

use sea_orm::{ConnectionTrait, DbBackend, DbErr, FromQueryResult, Statement};
use uuid::Uuid;

use crate::models::enums::TrackKind;

/// Aggregate project counts across lifecycle statuses and awards.
#[derive(Debug, Clone, FromQueryResult)]
pub struct ProjectCountsRow {
    /// Count of `DRAFT` projects.
    pub draft_count: i64,
    /// Count of `SUBMITTED` projects.
    pub submitted_count: i64,
    /// Count of `DISQUALIFIED` projects.
    pub disqualified_count: i64,
    /// Total rows in `project_awards`.
    pub total_awards: i64,
}

/// Per-track submitted project count row.
#[derive(Debug, Clone, FromQueryResult)]
pub struct TrackProjectCountRow {
    /// Track UUID.
    pub track_id: Uuid,
    /// Track display name.
    pub track_name: String,
    /// Track kind (`MAIN` or `SPONSOR`).
    pub track_kind: TrackKind,
    /// Number of `SUBMITTED` projects targeting this track.
    pub project_count: i64,
}

/// Returns `(draft, submitted, disqualified, total_awards)` counts.
pub async fn get_project_counts_row<C: ConnectionTrait>(db: &C) -> Result<ProjectCountsRow, DbErr> {
    let stmt = Statement::from_string(
        DbBackend::Postgres,
        r"SELECT
            (SELECT COUNT(*)::bigint FROM projects WHERE status = 'DRAFT') AS draft_count,
            (SELECT COUNT(*)::bigint FROM projects WHERE status = 'SUBMITTED') AS submitted_count,
            (SELECT COUNT(*)::bigint FROM projects WHERE status = 'DISQUALIFIED') AS disqualified_count,
            (SELECT COUNT(*)::bigint FROM project_awards) AS total_awards",
    );

    Ok(ProjectCountsRow::find_by_statement(stmt)
        .one(db)
        .await?
        .unwrap_or(ProjectCountsRow {
            draft_count: 0,
            submitted_count: 0,
            disqualified_count: 0,
            total_awards: 0,
        }))
}

/// Returns submitted project counts for every track ordered by `(display_order, created_at, id)`.
pub async fn get_track_project_counts<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<TrackProjectCountRow>, DbErr> {
    TrackProjectCountRow::find_by_statement(Statement::from_string(
        DbBackend::Postgres,
        r"SELECT
            t.id AS track_id,
            t.name AS track_name,
            t.kind AS track_kind,
            CASE
              WHEN t.kind = 'MAIN' THEN (
                SELECT COUNT(*)::bigint
                FROM projects p
                WHERE p.main_track_id = t.id AND p.status = 'SUBMITTED'
              )
              ELSE (
                SELECT COUNT(*)::bigint
                FROM project_sponsor_applications psa
                JOIN projects p ON p.id = psa.project_id
                WHERE psa.track_id = t.id AND p.status = 'SUBMITTED'
              )
            END AS project_count
          FROM tracks t
          ORDER BY t.display_order ASC, t.created_at ASC, t.id ASC",
    ))
    .all(db)
    .await
}

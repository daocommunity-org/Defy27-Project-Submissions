//! Checks whether any `SUBMITTED` project references a track as main track or sponsor application.

use sea_orm::{ConnectionTrait, DbBackend, DbErr, FromQueryResult, Statement};
use uuid::Uuid;

#[derive(Debug, FromQueryResult)]
struct ExistsRow {
    has_ref: bool,
}

/// Returns `true` if any `SUBMITTED` (or previously-submitted `DISQUALIFIED`) project references
/// `track_id` via `projects.main_track_id` or `project_sponsor_applications.track_id`.
pub async fn has_submitted_project_referencing_track<C: ConnectionTrait>(
    db: &C,
    track_id: Uuid,
) -> Result<bool, DbErr> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r"SELECT (
            EXISTS (
                SELECT 1 FROM projects p
                WHERE (p.status = 'SUBMITTED' OR (p.status = 'DISQUALIFIED' AND p.submitted_at IS NOT NULL))
                  AND p.main_track_id = $1
            )
            OR EXISTS (
                SELECT 1 FROM project_sponsor_applications psa
                JOIN projects p ON p.id = psa.project_id
                WHERE (p.status = 'SUBMITTED' OR (p.status = 'DISQUALIFIED' AND p.submitted_at IS NOT NULL))
                  AND psa.track_id = $1
            )
          ) AS has_ref",
        [track_id.into()],
    );

    Ok(ExistsRow::find_by_statement(stmt)
        .one(db)
        .await?
        .is_some_and(|r| r.has_ref))
}

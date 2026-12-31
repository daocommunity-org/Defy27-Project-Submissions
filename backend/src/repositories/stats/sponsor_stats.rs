//! SQL aggregate queries scoped strictly to one sponsor organization.

use sea_orm::{ConnectionTrait, DbBackend, DbErr, FromQueryResult, Statement};
use uuid::Uuid;

/// Summary counts for a sponsor organization.
#[derive(Debug, Clone, FromQueryResult)]
pub struct SponsorOverviewRow {
    /// Total `SUBMITTED` projects across the entire hackathon.
    pub total_submitted_projects: i64,
    /// Distinct `SUBMITTED` projects that applied to at least one track owned by this sponsor.
    pub applied_to_us_count: i64,
}

/// Per-track submitted applicant and feedback rating aggregate for one sponsor organization.
#[derive(Debug, Clone, FromQueryResult)]
pub struct SponsorTrackStatRow {
    /// Track UUID owned by the sponsor.
    pub track_id: Uuid,
    /// Track display name.
    pub track_name: String,
    /// Number of `SUBMITTED` projects applying to this track.
    pub submitted_applicant_count: i64,
    /// Number of those applications with a non-null `feedback_rating` (`1..=10`).
    pub rated_count: i64,
    /// Average `feedback_rating` across rated `SUBMITTED` applicants (`None` if zero rated).
    pub average_feedback_rating: Option<f64>,
}

/// Fetches global submitted count and distinct submitted projects that applied to `sponsor_id`.
pub async fn get_sponsor_overview_row<C: ConnectionTrait>(
    db: &C,
    sponsor_id: Uuid,
) -> Result<SponsorOverviewRow, DbErr> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r"SELECT
            (SELECT COUNT(*)::bigint FROM projects WHERE status = 'SUBMITTED') AS total_submitted_projects,
            (SELECT COUNT(DISTINCT p.id)::bigint
             FROM projects p
             JOIN project_sponsor_applications psa ON psa.project_id = p.id
             JOIN tracks t ON t.id = psa.track_id
             WHERE p.status = 'SUBMITTED' AND t.kind = 'SPONSOR' AND t.sponsor_id = $1) AS applied_to_us_count",
        [sponsor_id.into()],
    );

    Ok(SponsorOverviewRow::find_by_statement(stmt)
        .one(db)
        .await?
        .unwrap_or(SponsorOverviewRow {
            total_submitted_projects: 0,
            applied_to_us_count: 0,
        }))
}

/// Fetches per-track submitted applicant count and average feedback rating strictly for `sponsor_id`.
pub async fn get_sponsor_track_stats<C: ConnectionTrait>(
    db: &C,
    sponsor_id: Uuid,
) -> Result<Vec<SponsorTrackStatRow>, DbErr> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r"SELECT
            t.id AS track_id,
            t.name AS track_name,
            COUNT(p.id)::bigint AS submitted_applicant_count,
            COUNT(psa.feedback_rating) FILTER (WHERE p.id IS NOT NULL)::bigint AS rated_count,
            AVG(psa.feedback_rating::double precision) FILTER (WHERE p.id IS NOT NULL) AS average_feedback_rating
          FROM tracks t
          LEFT JOIN project_sponsor_applications psa ON psa.track_id = t.id
          LEFT JOIN projects p ON p.id = psa.project_id AND p.status = 'SUBMITTED'
          WHERE t.kind = 'SPONSOR' AND t.sponsor_id = $1
          GROUP BY t.id, t.name, t.display_order, t.created_at
          ORDER BY t.display_order ASC, t.created_at ASC, t.id ASC",
        [sponsor_id.into()],
    );

    SponsorTrackStatRow::find_by_statement(stmt).all(db).await
}

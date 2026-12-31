//! SQL aggregate query for team and membership statistics.

use sea_orm::{ConnectionTrait, DbBackend, DbErr, FromQueryResult, Statement};

/// Aggregate team and membership counts.
#[derive(Debug, Clone, FromQueryResult)]
pub struct TeamStatsRow {
    /// Total teams created.
    pub total_teams: i64,
    /// Teams with member count inside `[min_team_size, max_team_size]`.
    pub valid_size_teams: i64,
    /// Teams with member count outside `[min_team_size, max_team_size]`.
    pub invalid_size_teams: i64,
    /// Total rows in `team_members`.
    pub total_members: i64,
}

/// Returns team count, valid/invalid size breakdown, and total member count.
pub async fn get_team_stats_row<C: ConnectionTrait>(
    db: &C,
    min_team_size: i32,
    max_team_size: i32,
) -> Result<TeamStatsRow, DbErr> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r"WITH team_sizes AS (
            SELECT t.id, COUNT(tm.user_id) AS member_count
            FROM teams t
            LEFT JOIN team_members tm ON tm.team_id = t.id
            GROUP BY t.id
          )
          SELECT
            COUNT(*)::bigint AS total_teams,
            COUNT(*) FILTER (WHERE member_count BETWEEN $1 AND $2)::bigint AS valid_size_teams,
            COUNT(*) FILTER (WHERE member_count NOT BETWEEN $1 AND $2)::bigint AS invalid_size_teams,
            COALESCE(SUM(member_count), 0)::bigint AS total_members
          FROM team_sizes",
        [
            i64::from(min_team_size).into(),
            i64::from(max_team_size).into(),
        ],
    );

    Ok(TeamStatsRow::find_by_statement(stmt)
        .one(db)
        .await?
        .unwrap_or(TeamStatsRow {
            total_teams: 0,
            valid_size_teams: 0,
            invalid_size_teams: 0,
            total_members: 0,
        }))
}

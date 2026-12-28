//! SQL aggregate query for allowlist counts grouped by role.

use sea_orm::{ConnectionTrait, DbBackend, DbErr, FromQueryResult, Statement};

use crate::models::enums::PlatformRole;

/// Raw aggregate counts for one allowlist role.
#[derive(Debug, Clone, FromQueryResult)]
pub struct AllowlistRoleCountRow {
    /// Platform role (`PARTICIPANT`, `SPONSOR`, or `OC`).
    pub role: PlatformRole,
    /// Number of active (`revoked_at IS NULL`) entries.
    pub active_count: i64,
    /// Number of revoked (`revoked_at IS NOT NULL`) entries.
    pub revoked_count: i64,
    /// Number of active entries already bound to a user (`user_id IS NOT NULL`).
    pub registered_active_count: i64,
}

/// Returns active, revoked, and registered-active allowlist counts grouped by `role`.
pub async fn get_allowlist_role_counts<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<AllowlistRoleCountRow>, DbErr> {
    AllowlistRoleCountRow::find_by_statement(Statement::from_string(
        DbBackend::Postgres,
        r"SELECT
            role,
            COUNT(*) FILTER (WHERE revoked_at IS NULL) AS active_count,
            COUNT(*) FILTER (WHERE revoked_at IS NOT NULL) AS revoked_count,
            COUNT(*) FILTER (WHERE revoked_at IS NULL AND user_id IS NOT NULL) AS registered_active_count
          FROM allowlist
          GROUP BY role",
    ))
    .all(db)
    .await
}

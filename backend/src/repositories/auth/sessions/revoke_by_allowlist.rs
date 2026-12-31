//! Revokes all active sessions bound to a specific `allowlist` entry.

use chrono::{DateTime, FixedOffset};
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::sessions;

/// Revokes all unrevoked sessions referencing `allowlist_id` and returns the affected row count.
pub async fn revoke_sessions_by_allowlist_id<C: ConnectionTrait>(
    db: &C,
    allowlist_id: Uuid,
    now: DateTime<FixedOffset>,
) -> Result<u64, DbErr> {
    let result = sessions::Entity::update_many()
        .col_expr(sessions::Column::RevokedAt, Expr::value(Some(now)))
        .filter(sessions::Column::AllowlistId.eq(allowlist_id))
        .filter(sessions::Column::RevokedAt.is_null())
        .exec(db)
        .await?;
    Ok(result.rows_affected)
}

//! Revokes all active root `ADMIN` sessions.

use chrono::{DateTime, FixedOffset};
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::sessions;

/// Revokes all unrevoked sessions with `admin_access = true` and returns the affected row count.
pub async fn revoke_all_admin_sessions<C: ConnectionTrait>(
    db: &C,
    now: DateTime<FixedOffset>,
) -> Result<u64, DbErr> {
    let result = sessions::Entity::update_many()
        .col_expr(sessions::Column::RevokedAt, Expr::value(Some(now)))
        .filter(sessions::Column::AdminAccess.eq(true))
        .filter(sessions::Column::RevokedAt.is_null())
        .exec(db)
        .await?;
    Ok(result.rows_affected)
}

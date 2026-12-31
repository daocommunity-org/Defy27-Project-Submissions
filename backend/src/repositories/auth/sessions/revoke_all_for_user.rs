//! Revokes all active sessions for a user.

use chrono::{DateTime, FixedOffset};
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::sessions;

/// Revokes all active sessions for `user_id` and returns the affected row count.
pub async fn revoke_all_user_sessions<C: ConnectionTrait>(
    db: &C,
    user_id: Uuid,
    now: DateTime<FixedOffset>,
) -> Result<u64, DbErr> {
    let result = sessions::Entity::update_many()
        .col_expr(sessions::Column::RevokedAt, Expr::value(Some(now)))
        .filter(sessions::Column::UserId.eq(user_id))
        .filter(sessions::Column::RevokedAt.is_null())
        .exec(db)
        .await?;
    Ok(result.rows_affected)
}

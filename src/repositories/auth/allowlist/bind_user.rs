//! Atomically binds `user_id` onto an unbound, active `allowlist` row.

use chrono::{DateTime, FixedOffset};
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::allowlist;

/// Atomically sets `user_id`, `updated_at`, and `updated_by` on an `allowlist` row when `user_id IS NULL AND revoked_at IS NULL`.
pub async fn bind_allowlist_user<C: ConnectionTrait>(
    db: &C,
    entry: allowlist::Model,
    user_id: Uuid,
    now: DateTime<FixedOffset>,
) -> Result<(), DbErr> {
    let result = allowlist::Entity::update_many()
        .col_expr(allowlist::Column::UserId, Expr::value(Some(user_id)))
        .col_expr(allowlist::Column::UpdatedAt, Expr::value(now))
        .col_expr(allowlist::Column::UpdatedBy, Expr::value(Some(user_id)))
        .filter(allowlist::Column::Id.eq(entry.id))
        .filter(allowlist::Column::UserId.is_null())
        .filter(allowlist::Column::RevokedAt.is_null())
        .exec(db)
        .await?;

    if result.rows_affected != 1 {
        return Err(DbErr::RecordNotUpdated);
    }

    Ok(())
}

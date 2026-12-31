//! Atomically binds `user_id` onto an unbound, active `admin_login_allowlist` row.

use chrono::{DateTime, FixedOffset};
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::admin_login_allowlist;

/// Atomically sets `user_id`, `updated_at`, and `updated_by` on the singleton `admin_login_allowlist` row when `user_id IS NULL AND revoked_at IS NULL`.
pub async fn bind_admin_user<C: ConnectionTrait>(
    db: &C,
    admin: admin_login_allowlist::Model,
    user_id: Uuid,
    now: DateTime<FixedOffset>,
) -> Result<(), DbErr> {
    let result = admin_login_allowlist::Entity::update_many()
        .col_expr(
            admin_login_allowlist::Column::UserId,
            Expr::value(Some(user_id)),
        )
        .col_expr(admin_login_allowlist::Column::UpdatedAt, Expr::value(now))
        .col_expr(
            admin_login_allowlist::Column::UpdatedBy,
            Expr::value(Some(user_id)),
        )
        .filter(admin_login_allowlist::Column::Singleton.eq(admin.singleton))
        .filter(admin_login_allowlist::Column::UserId.is_null())
        .filter(admin_login_allowlist::Column::RevokedAt.is_null())
        .exec(db)
        .await?;

    if result.rows_affected != 1 {
        return Err(DbErr::RecordNotUpdated);
    }

    Ok(())
}

//! Finds an active `admin_login_allowlist` entry by email.

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::admin_login_allowlist;

/// Finds an active singleton `admin_login_allowlist` entry matching `email` case-insensitively.
pub async fn find_active_admin_allowlist<C: ConnectionTrait>(
    db: &C,
    email: &str,
) -> Result<Option<admin_login_allowlist::Model>, DbErr> {
    admin_login_allowlist::Entity::find_by_id(true)
        .filter(Expr::cust_with_values(
            "lower(email) = $1",
            [email.to_string()],
        ))
        .filter(admin_login_allowlist::Column::RevokedAt.is_null())
        .one(db)
        .await
}

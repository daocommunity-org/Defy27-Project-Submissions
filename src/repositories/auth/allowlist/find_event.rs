//! Finds an active `allowlist` entry by email.

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::allowlist;

/// Finds an active `allowlist` entry matching `email` case-insensitively.
pub async fn find_active_allowlist<C: ConnectionTrait>(
    db: &C,
    email: &str,
) -> Result<Option<allowlist::Model>, DbErr> {
    allowlist::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(email) = $1",
            [email.to_string()],
        ))
        .filter(allowlist::Column::RevokedAt.is_null())
        .one(db)
        .await
}

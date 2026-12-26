//! Finds a user by case-insensitive email.

use sea_orm::sea_query::Expr;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::users;

/// Finds a user by case-insensitive email (trimmed).
pub async fn find_user_by_email<C: ConnectionTrait>(
    db: &C,
    email: &str,
) -> Result<Option<users::Model>, DbErr> {
    users::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(email) = lower($1)",
            [email.trim().to_string()],
        ))
        .one(db)
        .await
}

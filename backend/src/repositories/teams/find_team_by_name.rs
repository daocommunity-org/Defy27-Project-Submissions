//! Case-insensitive trimmed lookup for team name uniqueness checks.

use sea_orm::sea_query::Expr;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::teams;

/// Finds a team matching `name` case-insensitively after trimming.
pub async fn find_team_by_name<C: ConnectionTrait>(
    db: &C,
    name: &str,
) -> Result<Option<teams::Model>, DbErr> {
    teams::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(trim(name)) = lower(trim($1))",
            [name],
        ))
        .one(db)
        .await
}

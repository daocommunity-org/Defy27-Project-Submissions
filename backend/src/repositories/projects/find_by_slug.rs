//! Fetches a project by its slug (case-insensitive).

use sea_orm::sea_query::Expr;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::projects;

/// Returns the project matching `slug` case-insensitively, if present.
pub async fn find_project_by_slug<C: ConnectionTrait>(
    db: &C,
    slug: &str,
) -> Result<Option<projects::Model>, DbErr> {
    projects::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(projects.slug) = lower($1)",
            [slug.trim().to_string()],
        ))
        .one(db)
        .await
}

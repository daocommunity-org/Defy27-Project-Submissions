//! Batch fetches `project_sponsor_applications` rows for multiple projects, optionally scoped to one sponsor org.

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::models::project_sponsor_applications;

/// Returns sponsor applications belonging to `project_ids`.
///
/// When `sponsor_id` is `Some(sid)`, filters in SQL to applications targeting tracks
/// owned by `sid` so other sponsors' applications and feedback are never loaded.
pub async fn list_sponsor_apps_by_project_ids<C: ConnectionTrait>(
    db: &C,
    project_ids: &[Uuid],
    sponsor_id: Option<Uuid>,
) -> Result<Vec<project_sponsor_applications::Model>, DbErr> {
    if project_ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut query = project_sponsor_applications::Entity::find()
        .filter(project_sponsor_applications::Column::ProjectId.is_in(project_ids.iter().copied()));

    if let Some(sid) = sponsor_id {
        query = query.filter(Expr::cust_with_values(
            "EXISTS (SELECT 1 FROM tracks t WHERE t.id = project_sponsor_applications.track_id AND t.sponsor_id = $1)",
            [sid],
        ));
    }

    query
        .order_by(project_sponsor_applications::Column::CreatedAt, Order::Asc)
        .order_by(project_sponsor_applications::Column::Id, Order::Asc)
        .all(db)
        .await
}

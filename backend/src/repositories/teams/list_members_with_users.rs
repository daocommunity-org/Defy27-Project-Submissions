//! Batch-loads team memberships joined with user profiles (zero N+1 queries).

use std::collections::HashMap;

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::models::{team_members, users};

/// Returns `(team_members::Model, users::Model)` pairs for all given `team_ids`,
/// ordered by `joined_at ASC, user_id ASC`.
pub async fn list_team_members_with_users<C: ConnectionTrait>(
    db: &C,
    team_ids: &[Uuid],
) -> Result<Vec<(team_members::Model, users::Model)>, DbErr> {
    if team_ids.is_empty() {
        return Ok(Vec::new());
    }

    let members = team_members::Entity::find()
        .filter(team_members::Column::TeamId.is_in(team_ids.iter().copied()))
        .order_by(team_members::Column::JoinedAt, Order::Asc)
        .order_by(team_members::Column::UserId, Order::Asc)
        .all(db)
        .await?;

    if members.is_empty() {
        return Ok(Vec::new());
    }

    let user_ids: Vec<Uuid> = members.iter().map(|m| m.user_id).collect();
    let user_map: HashMap<Uuid, users::Model> = users::Entity::find()
        .filter(users::Column::Id.is_in(user_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|u| (u.id, u))
        .collect();

    Ok(members
        .into_iter()
        .filter_map(|m| user_map.get(&m.user_id).cloned().map(|u| (m, u)))
        .collect())
}

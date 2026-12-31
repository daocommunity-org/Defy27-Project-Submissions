//! Paginated, filterable team listing query for OC and root `ADMIN`.

use sea_orm::sea_query::Expr;
use sea_orm::{
    ConnectionTrait, DbErr, EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder,
};

use crate::models::teams;
use crate::repositories::teams::AdminTeamFilter;
use crate::utils::db::escape_like_pattern;

/// Returns a page of teams matching `filter` plus the total matching count.
pub async fn list_admin_teams<C: ConnectionTrait>(
    db: &C,
    filter: &AdminTeamFilter,
) -> Result<(Vec<teams::Model>, u64), DbErr> {
    let mut query = teams::Entity::find();

    if let Some(ref q) = filter.q {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", escape_like_pattern(trimmed));
            query = query.filter(Expr::cust_with_values(
                r"(teams.name ILIKE $1 ESCAPE '\' OR teams.join_code ILIKE $1 ESCAPE '\' OR EXISTS (SELECT 1 FROM team_members tm JOIN users u ON u.id = tm.user_id WHERE tm.team_id = teams.id AND (u.email ILIKE $1 ESCAPE '\' OR u.display_name ILIKE $1 ESCAPE '\')))",
                [pattern],
            ));
        }
    }

    if let Some(min_members) = filter.min_members {
        let min_i64 = i64::try_from(min_members).unwrap_or(i64::MAX);
        query = query.filter(Expr::cust_with_values(
            "(SELECT COUNT(*) FROM team_members tm WHERE tm.team_id = teams.id) >= $1",
            [min_i64],
        ));
    }

    if let Some(max_members) = filter.max_members {
        let max_i64 = i64::try_from(max_members).unwrap_or(i64::MAX);
        query = query.filter(Expr::cust_with_values(
            "(SELECT COUNT(*) FROM team_members tm WHERE tm.team_id = teams.id) <= $1",
            [max_i64],
        ));
    }

    if let Some(valid_size) = filter.valid_size {
        let sql = if valid_size {
            "(SELECT COUNT(*) FROM team_members tm WHERE tm.team_id = teams.id) BETWEEN $1 AND $2"
        } else {
            "(SELECT COUNT(*) FROM team_members tm WHERE tm.team_id = teams.id) NOT BETWEEN $1 AND $2"
        };
        query = query.filter(Expr::cust_with_values(
            sql,
            [
                i64::from(filter.event_min_size),
                i64::from(filter.event_max_size),
            ],
        ));
    }

    let total = query.clone().count(db).await?;
    let page_index = filter.page.saturating_sub(1);
    let items = query
        .order_by(teams::Column::CreatedAt, Order::Desc)
        .order_by(teams::Column::Id, Order::Desc)
        .paginate(db, filter.limit)
        .fetch_page(page_index)
        .await?;

    Ok((items, total))
}

//! Paginated, filtered listing query for `allowlist`.

use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, PaginatorTrait, QueryFilter,
    QueryOrder,
};

use crate::models::allowlist;
use crate::repositories::auth::allowlist::AllowlistFilter;
use crate::utils::db::escape_like_pattern;

/// Returns a page of `allowlist` rows matching `filter` plus the total matching count.
pub async fn list_allowlist<C: ConnectionTrait>(
    db: &C,
    filter: &AllowlistFilter,
) -> Result<(Vec<allowlist::Model>, u64), DbErr> {
    let mut query = allowlist::Entity::find()
        .filter(allowlist::Column::Role.is_in(filter.allowed_roles.clone()));

    if let Some(role) = filter.role {
        query = query.filter(allowlist::Column::Role.eq(role));
    }

    if let Some(is_active) = filter.is_active {
        query = if is_active {
            query.filter(allowlist::Column::RevokedAt.is_null())
        } else {
            query.filter(allowlist::Column::RevokedAt.is_not_null())
        };
    }

    if let Some(registered) = filter.registered {
        query = if registered {
            query.filter(allowlist::Column::UserId.is_not_null())
        } else {
            query.filter(allowlist::Column::UserId.is_null())
        };
    }

    if let Some(sponsor_id) = filter.sponsor_id {
        query = query.filter(allowlist::Column::SponsorId.eq(sponsor_id));
    }

    if let Some(ref q) = filter.q {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", escape_like_pattern(trimmed));
            query = query.filter(Expr::cust_with_values(
                r"email ILIKE $1 ESCAPE '\'",
                [pattern],
            ));
        }
    }

    let total = query.clone().count(db).await?;
    let page_index = filter.page.saturating_sub(1);
    let items = query
        .order_by(allowlist::Column::CreatedAt, Order::Desc)
        .order_by(allowlist::Column::Id, Order::Desc)
        .paginate(db, filter.limit)
        .fetch_page(page_index)
        .await?;

    Ok((items, total))
}

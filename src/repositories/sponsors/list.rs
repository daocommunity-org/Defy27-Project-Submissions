//! Paginated, searchable listing query for `sponsors`.

use sea_orm::sea_query::Expr;
use sea_orm::{
    ConnectionTrait, DbErr, EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder,
};

use crate::models::sponsors;
use crate::repositories::sponsors::SponsorFilter;
use crate::utils::db::escape_like_pattern;

/// Returns a page of sponsor organizations matching `filter` plus the total matching count.
pub async fn list_sponsors<C: ConnectionTrait>(
    db: &C,
    filter: &SponsorFilter,
) -> Result<(Vec<sponsors::Model>, u64), DbErr> {
    let mut query = sponsors::Entity::find();

    if let Some(ref q) = filter.q {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", escape_like_pattern(trimmed));
            query = query.filter(Expr::cust_with_values(
                r"name ILIKE $1 ESCAPE '\'",
                [pattern],
            ));
        }
    }

    let total = query.clone().count(db).await?;
    let page_index = filter.page.saturating_sub(1);
    let items = query
        .order_by(sponsors::Column::Name, Order::Asc)
        .order_by(sponsors::Column::Id, Order::Asc)
        .paginate(db, filter.limit)
        .fetch_page(page_index)
        .await?;

    Ok((items, total))
}

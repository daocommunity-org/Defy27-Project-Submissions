//! Updates an existing sponsor organization.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::sponsors;

/// Persists changes to a `sponsors` row within the caller's connection or transaction.
pub async fn update_sponsor<C: ConnectionTrait>(
    db: &C,
    model: sponsors::ActiveModel,
) -> Result<sponsors::Model, DbErr> {
    model.update(db).await
}

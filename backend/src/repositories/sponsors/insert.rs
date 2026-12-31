//! Inserts a new sponsor organization.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::sponsors;

/// Inserts a new `sponsors` row within the caller's connection or transaction.
pub async fn insert_sponsor<C: ConnectionTrait>(
    db: &C,
    model: sponsors::ActiveModel,
) -> Result<sponsors::Model, DbErr> {
    model.insert(db).await
}

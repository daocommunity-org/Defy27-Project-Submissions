//! Inserts a new OIDC identity binding.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::identities;

/// Inserts a new OIDC identity binding.
pub async fn insert_identity<C: ConnectionTrait>(
    db: &C,
    model: identities::ActiveModel,
) -> Result<identities::Model, DbErr> {
    model.insert(db).await
}

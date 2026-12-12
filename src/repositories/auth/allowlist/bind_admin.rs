//! Binds `user_id` onto the singleton `admin_login_allowlist` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr, Set};
use uuid::Uuid;

use crate::models::admin_login_allowlist;

/// Binds `user_id` onto the singleton `admin_login_allowlist` row.
pub async fn bind_admin_user<C: ConnectionTrait>(
    db: &C,
    admin: admin_login_allowlist::Model,
    user_id: Uuid,
) -> Result<admin_login_allowlist::Model, DbErr> {
    let mut active: admin_login_allowlist::ActiveModel = admin.into();
    active.user_id = Set(Some(user_id));
    active.update(db).await
}

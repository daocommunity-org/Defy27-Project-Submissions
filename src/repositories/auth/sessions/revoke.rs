//! Revokes a single session.

use chrono::{DateTime, FixedOffset};
use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr, Set};

use crate::models::sessions;

/// Revokes a single session.
pub async fn revoke_session<C: ConnectionTrait>(
    db: &C,
    session: sessions::Model,
    now: DateTime<FixedOffset>,
) -> Result<sessions::Model, DbErr> {
    let mut active: sessions::ActiveModel = session.into();
    active.revoked_at = Set(Some(now));
    active.update(db).await
}

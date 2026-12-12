//! Updates a session's `csrf_hash`.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr, Set};

use crate::models::sessions;

/// Updates a session's `csrf_hash`.
pub async fn update_session_csrf<C: ConnectionTrait>(
    db: &C,
    session: sessions::Model,
    csrf_hash: Vec<u8>,
) -> Result<sessions::Model, DbErr> {
    let mut active: sessions::ActiveModel = session.into();
    active.csrf_hash = Set(csrf_hash);
    active.update(db).await
}

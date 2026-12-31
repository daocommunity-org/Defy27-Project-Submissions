//! Finds an OIDC identity by `(issuer, subject)`.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};

use crate::models::identities;

/// Finds an identity by `(issuer, subject)`.
pub async fn find_identity<C: ConnectionTrait>(
    db: &C,
    issuer: &str,
    subject: &str,
) -> Result<Option<identities::Model>, DbErr> {
    identities::Entity::find_by_id((issuer.to_string(), subject.to_string()))
        .one(db)
        .await
}

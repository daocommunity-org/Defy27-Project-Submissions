//! SeaORM entity for the `oauth_login_attempts` table.

use sea_orm::entity::prelude::*;

/// Short-lived, single-use OAuth 2.0 / OIDC correlation attempt.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "oauth_login_attempts")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub state_hash: Vec<u8>,
    pub browser_binding_hash: Vec<u8>,
    pub nonce_hash: Vec<u8>,
    pub pkce_ciphertext: Vec<u8>,
    pub created_at: DateTimeWithTimeZone,
    pub expires_at: DateTimeWithTimeZone,
    pub consumed_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

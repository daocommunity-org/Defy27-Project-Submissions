//! Migration adding optional HTTPS social/community URLs to `sponsors`.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0008_sponsor_socials.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0008_sponsor_socials.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0008_sponsor_socials.down.sql"))
            .await?;

        Ok(())
    }
}

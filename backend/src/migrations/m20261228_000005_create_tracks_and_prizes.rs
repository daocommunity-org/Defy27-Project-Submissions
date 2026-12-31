//! Migration creating `track_kind`, `tracks`, and `track_prizes` tables.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0005_tracks_and_prizes.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0005_tracks_and_prizes.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0005_tracks_and_prizes.down.sql"))
            .await?;

        Ok(())
    }
}

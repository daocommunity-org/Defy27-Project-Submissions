//! Migration expanding `tracks.description` and adding challenge details JSONB columns.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0009_track_challenge_details.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0009_track_challenge_details.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0009_track_challenge_details.down.sql"))
            .await?;

        Ok(())
    }
}

//! Initial migration creating identity, auth, event settings, allowlist, and session tables.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0001_auth_tables.up.sql` and `sql/0001_auth_tables.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0001_auth_tables.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0001_auth_tables.down.sql"))
            .await?;

        Ok(())
    }
}

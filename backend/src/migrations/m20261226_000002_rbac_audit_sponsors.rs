//! Migration adding standard audit columns, simplified `sponsors`, `allowlist.sponsor_id`, and `audit_logs`.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0002_rbac_audit_sponsors.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0002_rbac_audit_sponsors.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0002_rbac_audit_sponsors.down.sql"))
            .await?;

        Ok(())
    }
}

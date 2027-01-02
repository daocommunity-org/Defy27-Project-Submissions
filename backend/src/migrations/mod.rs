//! Database migrations managed by `sea-orm-migration`.

pub use sea_orm_migration::prelude::*;

mod m20261213_000001_create_auth_tables;
mod m20261226_000002_rbac_audit_sponsors;
mod m20261226_000003_event_settings_constraints;
mod m20261228_000004_create_teams_tables;
mod m20261228_000005_create_tracks_and_prizes;
mod m20261228_000006_create_projects_tables;
mod m20261228_000007_create_project_awards;
mod m20270102_000008_add_sponsor_socials;
mod m20270102_000009_add_track_challenge_details;
mod m20270102_000010_unique_project_award_prize;
mod m20270102_000011_add_event_manual_switches;
mod m20270102_000012_add_project_submitted_snapshot;

/// Registers and executes all database migrations in order.
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261213_000001_create_auth_tables::Migration),
            Box::new(m20261226_000002_rbac_audit_sponsors::Migration),
            Box::new(m20261226_000003_event_settings_constraints::Migration),
            Box::new(m20261228_000004_create_teams_tables::Migration),
            Box::new(m20261228_000005_create_tracks_and_prizes::Migration),
            Box::new(m20261228_000006_create_projects_tables::Migration),
            Box::new(m20261228_000007_create_project_awards::Migration),
            Box::new(m20270102_000008_add_sponsor_socials::Migration),
            Box::new(m20270102_000009_add_track_challenge_details::Migration),
            Box::new(m20270102_000010_unique_project_award_prize::Migration),
            Box::new(m20270102_000011_add_event_manual_switches::Migration),
            Box::new(m20270102_000012_add_project_submitted_snapshot::Migration),
        ]
    }
}

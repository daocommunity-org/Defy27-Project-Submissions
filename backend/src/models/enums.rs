//! Shared PostgreSQL enum types mapped to SeaORM.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// Platform-wide and allowlist role enum (`platform_role` in PostgreSQL).
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "platform_role")]
pub enum PlatformRole {
    /// Allowlisted hackathon participant.
    #[sea_orm(string_value = "PARTICIPANT")]
    #[serde(rename = "PARTICIPANT")]
    Participant,
    /// Allowlisted sponsor representative.
    #[sea_orm(string_value = "SPONSOR")]
    #[serde(rename = "SPONSOR")]
    Sponsor,
    /// Organizing committee member.
    #[sea_orm(string_value = "OC")]
    #[serde(rename = "OC")]
    Oc,
    /// Global singleton platform administrator.
    #[sea_orm(string_value = "ADMIN")]
    #[serde(rename = "ADMIN")]
    Admin,
}

/// Hackathon track category (`track_kind` in PostgreSQL).
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "track_kind")]
pub enum TrackKind {
    /// Main hackathon track (`sponsor_id` must be `NULL`).
    #[sea_orm(string_value = "MAIN")]
    #[serde(rename = "MAIN")]
    Main,
    /// Sponsor-backed track (`sponsor_id` must reference `sponsors.id`).
    #[sea_orm(string_value = "SPONSOR")]
    #[serde(rename = "SPONSOR")]
    Sponsor,
}

/// Lifecycle state for a team's hackathon project (`project_status` in PostgreSQL).
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "project_status")]
pub enum ProjectStatus {
    /// Editable working draft hidden from sponsors and public showcase.
    #[sea_orm(string_value = "DRAFT")]
    #[serde(rename = "DRAFT")]
    Draft,
    /// Submitted project (editable by team until event `end_at`).
    #[sea_orm(string_value = "SUBMITTED")]
    #[serde(rename = "SUBMITTED")]
    Submitted,
    /// Disqualified by organizers (read-only for team).
    #[sea_orm(string_value = "DISQUALIFIED")]
    #[serde(rename = "DISQUALIFIED")]
    Disqualified,
}

/// Target blockchain deployment network (`deployment_network` in PostgreSQL).
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "deployment_network")]
pub enum DeploymentNetwork {
    /// Production mainnet deployment.
    #[sea_orm(string_value = "MAINNET")]
    #[serde(rename = "MAINNET")]
    Mainnet,
    /// Public testnet / devnet deployment.
    #[sea_orm(string_value = "TESTNET")]
    #[serde(rename = "TESTNET")]
    Testnet,
    /// Local node / simulator deployment.
    #[sea_orm(string_value = "LOCALNET")]
    #[serde(rename = "LOCALNET")]
    Localnet,
}

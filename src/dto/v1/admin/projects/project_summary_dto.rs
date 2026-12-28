//! Admin/OC project summary DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::projects::{ProjectAwardDto, ProjectTrackSummaryDto};
use crate::models::enums::ProjectStatus;

/// Project summary returned in `GET /api/v1/admin/projects` across all statuses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminProjectSummaryDto {
    /// Project UUID.
    pub id: Uuid,
    /// Stable public slug.
    pub slug: String,
    /// Lifecycle status (`DRAFT`, `SUBMITTED`, or `DISQUALIFIED`).
    pub status: ProjectStatus,
    /// Optimistic concurrency revision.
    pub revision: i32,
    /// Owning team UUID.
    pub team_id: Uuid,
    /// Owning team name.
    pub team_name: String,
    /// Number of members currently on the team.
    pub member_count: u64,
    /// Project name.
    pub name: Option<String>,
    /// Short tagline.
    pub tagline: Option<String>,
    /// Logo URL.
    pub logo_url: Option<String>,
    /// Selected `MAIN` track summary.
    pub main_track: Option<ProjectTrackSummaryDto>,
    /// Target blockchain names.
    pub chains: Vec<String>,
    /// Count of sponsor track applications attached to this project.
    pub sponsor_application_count: u64,
    /// Assigned winner prize tags.
    pub awards: Vec<ProjectAwardDto>,
    /// Timestamp when disqualified (`null` if not disqualified).
    pub disqualified_at: Option<DateTime<FixedOffset>>,
    /// Operator reason for disqualification (`null` if not disqualified).
    pub disqualification_reason: Option<String>,
    /// Timestamp when first submitted (`null` while `DRAFT`).
    pub submitted_at: Option<DateTime<FixedOffset>>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}

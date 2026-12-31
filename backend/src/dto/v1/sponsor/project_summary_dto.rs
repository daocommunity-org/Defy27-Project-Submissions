//! Sponsor portal project summary DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::projects::{
    EnrichedSponsorApplicationDto, ProjectAwardDto, ProjectTrackSummaryDto, TechStackDto,
};

/// Submitted project summary returned in `GET /api/v1/sponsor/projects`.
///
/// Includes all submitted projects, but `mySponsorApplications` contains **only**
/// applications targeting the authenticated sponsor organization's own tracks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorProjectSummaryDto {
    /// Project UUID.
    pub id: Uuid,
    /// Stable public slug.
    pub slug: String,
    /// Owning team UUID.
    pub team_id: Uuid,
    /// Owning team name.
    pub team_name: String,
    /// Project name.
    pub name: Option<String>,
    /// Short tagline.
    pub tagline: Option<String>,
    /// Logo URL.
    pub logo_url: Option<String>,
    /// Cover image URL.
    pub cover_image_url: Option<String>,
    /// Selected `MAIN` track summary.
    pub main_track: Option<ProjectTrackSummaryDto>,
    /// Target blockchain names.
    pub chains: Vec<String>,
    /// Categorized 6-bucket tech stack.
    pub tech_stack: TechStackDto,
    /// Whether this project applied to at least one track owned by the caller's sponsor org.
    pub applied_to_us: bool,
    /// Applications and feedback exclusively for the caller's sponsor org (`[]` if not applied).
    pub my_sponsor_applications: Vec<EnrichedSponsorApplicationDto>,
    /// Public winner prize badges awarded to this project.
    pub awards: Vec<ProjectAwardDto>,
    /// Timestamp when the project was first submitted.
    pub submitted_at: Option<DateTime<FixedOffset>>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}

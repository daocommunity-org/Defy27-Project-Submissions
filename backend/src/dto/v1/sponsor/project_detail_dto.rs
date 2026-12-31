//! Sponsor portal full project detail DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::projects::{
    DeploymentDto, EnrichedSponsorApplicationDto, GalleryImageDto, ProjectAwardDto,
    ProjectTrackSummaryDto, PublicTeamMemberDto, TechStackDto,
};

/// Detailed submitted project view returned by `GET /api/v1/sponsor/projects/{project_id}`.
///
/// Omits team member emails and other sponsors' applications/feedback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorProjectDetailDto {
    /// Project UUID.
    pub id: Uuid,
    /// Stable public slug.
    pub slug: String,
    /// Owning team UUID.
    pub team_id: Uuid,
    /// Owning team name.
    pub team_name: String,
    /// Public team member profiles (no emails).
    pub members: Vec<PublicTeamMemberDto>,
    /// Project name.
    pub name: Option<String>,
    /// Short tagline.
    pub tagline: Option<String>,
    /// Markdown description.
    pub description: Option<String>,
    /// Markdown architecture / build story.
    pub how_its_made: Option<String>,
    /// Selected `MAIN` track summary.
    pub main_track: Option<ProjectTrackSummaryDto>,
    /// Public repository HTTPS URL.
    pub source_code_url: Option<String>,
    /// Optional live demo HTTPS URL.
    pub live_demo_url: Option<String>,
    /// Optional Google Drive / Slides pitch deck HTTPS URL.
    pub pitch_deck_url: Option<String>,
    /// Logo URL.
    pub logo_url: Option<String>,
    /// Cover image URL.
    pub cover_image_url: Option<String>,
    /// Gallery images.
    pub gallery_images: Vec<GalleryImageDto>,
    /// Normalized YouTube demo video URL.
    pub demo_video_url: Option<String>,
    /// Categorized 6-bucket tech stack.
    pub tech_stack: TechStackDto,
    /// Target blockchain names.
    pub chains: Vec<String>,
    /// Deployed smart contracts / programs.
    pub deployments: Vec<DeploymentDto>,
    /// Whether this project applied to at least one track owned by the caller's sponsor org.
    pub applied_to_us: bool,
    /// Applications and feedback exclusively for the caller's sponsor org (`[]` if not applied).
    pub my_sponsor_applications: Vec<EnrichedSponsorApplicationDto>,
    /// Public winner prize badges awarded to this project.
    pub awards: Vec<ProjectAwardDto>,
    /// Timestamp when the project was first submitted.
    pub submitted_at: Option<DateTime<FixedOffset>>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}

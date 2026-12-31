//! Public showcase project detail DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::projects::{
    DeploymentDto, GalleryImageDto, ProjectAwardDto, ProjectTrackSummaryDto, PublicTeamMemberDto,
    TechStackDto,
};

/// Public-safe detail view returned by `GET /api/v1/showcase/projects/{slug}`.
///
/// Omits all private sponsor applications/feedback, member emails, join codes,
/// disqualification reasons, and audit actor UUIDs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowcaseProjectDetailDto {
    /// Project UUID.
    pub id: Uuid,
    /// Stable public slug.
    pub slug: String,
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
    /// Public winner prize badges awarded to this project.
    pub awards: Vec<ProjectAwardDto>,
    /// Timestamp when the project was first submitted.
    pub submitted_at: Option<DateTime<FixedOffset>>,
}

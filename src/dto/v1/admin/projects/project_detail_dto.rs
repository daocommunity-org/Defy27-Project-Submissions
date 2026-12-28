//! Full administrative/OC project detail DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::projects::{
    DeploymentDto, EnrichedSponsorApplicationDto, GalleryImageDto, ProjectAwardDto,
    ProjectCompletionDto, ProjectTrackSummaryDto, TechStackDto,
};
use crate::dto::v1::teams::TeamMemberDto;
use crate::models::enums::ProjectStatus;

/// Unrestricted project record returned to `OC` and root `ADMIN`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminProjectDetailDto {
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
    /// Full team member profiles including email addresses.
    pub members: Vec<TeamMemberDto>,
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
    /// All sponsor applications and feedback across every sponsor organization.
    pub sponsor_applications: Vec<EnrichedSponsorApplicationDto>,
    /// Assigned winner prize tags.
    pub awards: Vec<ProjectAwardDto>,
    /// Submission readiness checklist.
    pub completion: ProjectCompletionDto,
    /// Timestamp when disqualified (`null` if not disqualified).
    pub disqualified_at: Option<DateTime<FixedOffset>>,
    /// Operator reason for disqualification (`null` if not disqualified).
    pub disqualification_reason: Option<String>,
    /// Timestamp when first submitted (`null` while `DRAFT`).
    pub submitted_at: Option<DateTime<FixedOffset>>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// User UUID who created the project.
    pub created_by: Uuid,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
    /// User UUID who last updated the project.
    pub updated_by: Option<Uuid>,
}

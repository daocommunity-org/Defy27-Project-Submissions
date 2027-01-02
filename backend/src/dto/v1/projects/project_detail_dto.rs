//! Full project detail response returned by `/api/v1/projects*`.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::projects::{
    DeploymentDto, GalleryImageDto, ProjectCompletionDto, SponsorApplicationDto, TechStackDto,
};
use crate::models::enums::ProjectStatus;

/// Complete team project representation including multi-step fields and readiness checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetailDto {
    /// Project UUID.
    pub id: Uuid,
    /// Owning team UUID.
    pub team_id: Uuid,
    /// Stable public slug.
    pub slug: String,
    /// Lifecycle status (`DRAFT`, `SUBMITTED`, or `DISQUALIFIED`).
    pub status: ProjectStatus,
    /// Optimistic concurrency revision (pass as `expectedRevision` on writes).
    pub revision: i32,

    /// Step 1: Project name.
    pub name: Option<String>,
    /// Step 1: Short single-line tagline.
    pub tagline: Option<String>,
    /// Step 1: Markdown description.
    pub description: Option<String>,
    /// Step 1: Markdown architecture / build story.
    pub how_its_made: Option<String>,

    /// Step 2: Selected `MAIN` track UUID.
    pub main_track_id: Option<Uuid>,
    /// Step 2: Public repository HTTPS URL.
    pub source_code_url: Option<String>,
    /// Step 2: Optional live demo HTTPS URL.
    pub live_demo_url: Option<String>,
    /// Step 2: Optional Google Drive / Slides pitch deck HTTPS URL.
    pub pitch_deck_url: Option<String>,

    /// Step 3: Uploaded logo image URL.
    pub logo_url: Option<String>,
    /// Step 3: Uploaded cover image URL.
    pub cover_image_url: Option<String>,
    /// Step 3: Uploaded gallery images.
    pub gallery_images: Vec<GalleryImageDto>,
    /// Step 3: Normalized YouTube demo video URL.
    pub demo_video_url: Option<String>,

    /// Step 4: Categorized 6-bucket tech stack.
    pub tech_stack: TechStackDto,
    /// Step 4: Target blockchain names.
    pub chains: Vec<String>,
    /// Step 4: Deployed smart contracts / programs.
    pub deployments: Vec<DeploymentDto>,

    /// Step 5: Optional sponsor track applications.
    pub sponsor_applications: Vec<SponsorApplicationDto>,

    /// Checklist of missing required fields prior to submission.
    pub completion: ProjectCompletionDto,

    /// Revision captured in the last published `submitted_snapshot` (`null` while `DRAFT`).
    pub submitted_revision: Option<i32>,
    /// `true` when the working copy has saved edits newer than the last published submission.
    pub has_unpublished_changes: bool,
    /// Immutable snapshot of the last submitted version seen by judges, sponsors, and showcase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submitted_snapshot: Option<serde_json::Value>,

    /// Timestamp when project was first submitted (`null` while `DRAFT`).
    pub submitted_at: Option<DateTime<FixedOffset>>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}

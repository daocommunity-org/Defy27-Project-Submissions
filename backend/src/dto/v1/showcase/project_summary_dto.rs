//! Public showcase project summary DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::projects::{ProjectAwardDto, ProjectTrackSummaryDto, TechStackDto};

/// Public-safe summary of a submitted project returned in `GET /api/v1/showcase/projects`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowcaseProjectSummaryDto {
    /// Project UUID.
    pub id: Uuid,
    /// Stable public slug.
    pub slug: String,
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
    /// Public winner prize badges awarded to this project.
    pub awards: Vec<ProjectAwardDto>,
    /// Timestamp when the project was first submitted.
    pub submitted_at: Option<DateTime<FixedOffset>>,
}

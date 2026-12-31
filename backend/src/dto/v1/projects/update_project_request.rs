//! Request body for `PATCH /api/v1/projects/me`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::dto::v1::projects::{
    DeploymentDto, GalleryImageDto, SponsorApplicationInput, TechStackDto,
};
use crate::utils::serde::{deserialize_nullable_option, deserialize_nullable_uuid};

/// Multi-step partial update payload for the team's project (`expectedRevision` required).
///
/// Nullable fields distinguish omitted (`None`) from explicit `null` (`Some(None)`) so
/// draft fields can be cleared cleanly.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateProjectRequest {
    /// Optimistic concurrency revision read from the latest `GET`/`PATCH` response.
    #[validate(range(min = 0, message = "Must be at least 0"))]
    pub expected_revision: i32,

    /// Step 1: Project name (`null` or blank clears in `DRAFT`).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub name: Option<Option<String>>,
    /// Step 1: Single-line tagline (`<= 140` chars).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub tagline: Option<Option<String>>,
    /// Step 1: Markdown description (`<= 20000` chars).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub description: Option<Option<String>>,
    /// Step 1: Markdown build story (`<= 20000` chars).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub how_its_made: Option<Option<String>>,

    /// Step 2: Selected `MAIN` track UUID (`null` clears in `DRAFT`).
    #[serde(default, deserialize_with = "deserialize_nullable_uuid")]
    pub main_track_id: Option<Option<Uuid>>,
    /// Step 2: Source code HTTPS URL.
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub source_code_url: Option<Option<String>>,
    /// Step 2: Optional live demo HTTPS URL.
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub live_demo_url: Option<Option<String>>,
    /// Step 2: Optional Google Drive / Slides HTTPS URL.
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub pitch_deck_url: Option<Option<String>>,

    /// Step 3: Uploaded logo HTTPS URL.
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub logo_url: Option<Option<String>>,
    /// Step 3: Uploaded cover image HTTPS URL.
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub cover_image_url: Option<Option<String>>,
    /// Step 3: Replaces gallery images (`0..=6` items).
    #[serde(default)]
    pub gallery_images: Option<Vec<GalleryImageDto>>,
    /// Step 3: YouTube demo video HTTPS URL (normalized on save).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub demo_video_url: Option<Option<String>>,

    /// Step 4: Replaces the 6-category tech stack object.
    #[serde(default)]
    pub tech_stack: Option<TechStackDto>,
    /// Step 4: Replaces target blockchain names (`0..=10` items).
    #[serde(default)]
    pub chains: Option<Vec<String>>,
    /// Step 4: Replaces smart contract deployment entries (`0..=15` items).
    #[serde(default)]
    pub deployments: Option<Vec<DeploymentDto>>,

    /// Step 5: Replaces all sponsor track applications (`0..=10` items).
    #[serde(default)]
    pub sponsor_applications: Option<Vec<SponsorApplicationInput>>,
}

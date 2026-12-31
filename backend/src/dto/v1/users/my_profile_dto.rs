//! Response body for `GET /api/v1/users/me` and `PATCH /api/v1/users/me`.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::users::SponsorSummaryDto;
use crate::models::enums::PlatformRole;

/// Authenticated user's full profile, including email, live role, and optional sponsor org.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MyProfileDto {
    /// User UUID.
    pub id: Uuid,
    /// Normalized email address (private to the owner).
    pub email: String,
    /// Display name.
    pub display_name: String,
    /// Optional avatar URL.
    pub avatar_url: Option<String>,
    /// Optional GitHub profile URL.
    pub github_url: Option<String>,
    /// Optional LinkedIn profile URL.
    pub linkedin_url: Option<String>,
    /// Active platform role (`ADMIN`, `OC`, `SPONSOR`, or `PARTICIPANT`).
    pub role: PlatformRole,
    /// Linked sponsor organization details when `role == PlatformRole::Sponsor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sponsor: Option<SponsorSummaryDto>,
    /// Account creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last profile update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}

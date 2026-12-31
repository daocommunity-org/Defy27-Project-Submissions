//! Response body for public `GET /api/v1/users/{user_id}`.

use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::users::SponsorSummaryDto;
use crate::models::enums::PlatformRole;

/// Public-safe user profile omitting private fields (`email`, `disabledAt`, actor UUIDs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicProfileDto {
    /// User UUID.
    pub id: Uuid,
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
}

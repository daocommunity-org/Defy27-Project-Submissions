//! Request body for `PATCH /api/v1/admin/sponsors/{sponsorId}`.

use serde::Deserialize;
use validator::Validate;

use crate::utils::serde::deserialize_nullable_option;

/// Payload for partially updating a sponsor organization (`ADMIN` only).
///
/// Optional string fields distinguish omitted (`None`) from explicit `null` (`Some(None)`)
/// so callers can clear optional metadata cleanly.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateSponsorRequest {
    /// Optional updated organization name (`1..=120` chars after trimming).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub name: Option<String>,
    /// Optional updated logo URL (`null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub logo_url: Option<Option<String>>,
    /// Optional updated description (`null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub description: Option<Option<String>>,
    /// Optional updated website URL (`null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub website_url: Option<Option<String>>,
    /// Optional updated X (Twitter) profile URL (`https://`, `null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub x_url: Option<Option<String>>,
    /// Optional updated LinkedIn profile/company URL (`https://`, `null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub linkedin_url: Option<Option<String>>,
    /// Optional updated Instagram profile URL (`https://`, `null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub instagram_url: Option<Option<String>>,
    /// Optional updated GitHub organization/profile URL (`https://`, `null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub github_url: Option<Option<String>>,
    /// Optional updated Discord invite/server URL (`https://`, `null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub discord_url: Option<Option<String>>,
    /// Optional updated Telegram group/channel URL (`https://`, `null` clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub telegram_url: Option<Option<String>>,
}

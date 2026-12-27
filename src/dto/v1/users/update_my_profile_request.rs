//! Request body for `PATCH /api/v1/users/me`.

use serde::Deserialize;
use validator::Validate;

use crate::utils::serde::deserialize_nullable_option;

/// Partial profile update payload shared across `ADMIN`, `OC`, `SPONSOR`, and `PARTICIPANT`.
///
/// Nullable URL fields distinguish omitted (`None`) from explicit `null` (`Some(None)`)
/// so users can clear previously set URLs.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateMyProfileRequest {
    /// Optional updated display name (`1..=100` chars after trimming).
    #[validate(length(min = 1, max = 100, message = "Must be between 1 and 100 characters"))]
    pub display_name: Option<String>,
    /// Optional updated avatar URL (`null` or blank clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub avatar_url: Option<Option<String>>,
    /// Optional updated GitHub URL (`null` or blank clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub github_url: Option<Option<String>>,
    /// Optional updated LinkedIn URL (`null` or blank clears).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub linkedin_url: Option<Option<String>>,
}

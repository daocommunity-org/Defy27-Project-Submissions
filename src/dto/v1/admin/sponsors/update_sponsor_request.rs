//! Request body for `PATCH /api/v1/admin/sponsors/{sponsorId}`.

use serde::Deserialize;
use validator::Validate;

use crate::dto::v1::admin::nullable_string::deserialize_nullable_option;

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
}

//! Request body for `POST /api/v1/admin/sponsors`.

use serde::Deserialize;
use validator::Validate;

/// Payload for creating a simplified sponsor organization (`ADMIN` only).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateSponsorRequest {
    /// Sponsor company/organization name (`1..=120` chars after trimming).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub name: String,
    /// Optional logo URL (`http://` or `https://`).
    #[validate(length(max = 2048, message = "Must be at most 2048 characters"))]
    pub logo_url: Option<String>,
    /// Optional description (`<= 2000` chars).
    #[validate(length(max = 2000, message = "Must be at most 2000 characters"))]
    pub description: Option<String>,
    /// Optional website URL (`http://` or `https://`).
    #[validate(length(max = 2048, message = "Must be at most 2048 characters"))]
    pub website_url: Option<String>,
}

//! DTO for a labeled HTTPS link attached to a hackathon track.

use serde::{Deserialize, Serialize};
use validator::Validate;

/// Labeled external link (e.g. Discord, starter template, docs) for a track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrackResourceDto {
    /// Short display label (`1..=120` chars after trimming).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub label: String,
    /// Target `https://` URL (`<= 2048` chars).
    #[validate(length(min = 1, max = 2048, message = "Must be between 1 and 2048 characters"))]
    pub url: String,
}

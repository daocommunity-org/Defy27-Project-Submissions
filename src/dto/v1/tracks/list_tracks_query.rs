//! Query parameters for paginated `GET /api/v1/tracks`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::models::enums::TrackKind;

/// Paginated filter query for public track listings.
#[derive(Debug, Default, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListTracksQuery {
    /// 1-based page number (default `1`).
    #[validate(range(min = 1, message = "Must be at least 1"))]
    pub page: Option<u64>,
    /// Items per page (`1..=100`, default `25`).
    #[validate(range(min = 1, max = 100, message = "Must be between 1 and 100"))]
    pub limit: Option<u64>,
    /// Optional track category filter (`MAIN` or `SPONSOR`).
    pub kind: Option<TrackKind>,
    /// Optional sponsor organization UUID filter.
    pub sponsor_id: Option<Uuid>,
    /// Optional search query matching track name/description, sponsor name, or prize text.
    #[validate(length(max = 200, message = "Must be at most 200 characters"))]
    pub q: Option<String>,
}

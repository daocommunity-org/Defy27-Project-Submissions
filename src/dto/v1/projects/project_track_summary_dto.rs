//! Lightweight track summary DTO embedded in project read responses.

use serde::Serialize;
use uuid::Uuid;

use crate::models::enums::TrackKind;

/// Compact track reference embedded in sponsor, admin, and showcase project views.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectTrackSummaryDto {
    /// Track UUID.
    pub id: Uuid,
    /// Track display name.
    pub name: String,
    /// Track category (`MAIN` or `SPONSOR`).
    pub kind: TrackKind,
    /// Sponsor organization UUID when `kind == SPONSOR`.
    pub sponsor_id: Option<Uuid>,
    /// Sponsor organization name when `kind == SPONSOR`.
    pub sponsor_name: Option<String>,
}

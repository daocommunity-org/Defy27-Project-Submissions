//! Sponsor organization summary embedded in `SPONSOR` tracks.

use serde::Serialize;
use uuid::Uuid;

use crate::models::sponsors;

/// Public sponsor organization summary attached to `SPONSOR` tracks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackSponsorDto {
    /// Sponsor organization UUID.
    pub id: Uuid,
    /// Sponsor organization name.
    pub name: String,
    /// Optional logo URL.
    pub logo_url: Option<String>,
    /// Optional website URL.
    pub website_url: Option<String>,
}

impl From<sponsors::Model> for TrackSponsorDto {
    fn from(model: sponsors::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
            logo_url: model.logo_url,
            website_url: model.website_url,
        }
    }
}

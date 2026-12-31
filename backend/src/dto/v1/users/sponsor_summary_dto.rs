//! Sponsor organization summary embedded in `SPONSOR` user profiles.

use serde::Serialize;
use uuid::Uuid;

use crate::models::sponsors;

/// Public-safe sponsor organization summary shown on `SPONSOR` profiles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorSummaryDto {
    /// Sponsor organization UUID.
    pub id: Uuid,
    /// Sponsor organization name.
    pub name: String,
    /// Optional logo URL.
    pub logo_url: Option<String>,
    /// Optional description.
    pub description: Option<String>,
    /// Optional website URL.
    pub website_url: Option<String>,
}

impl From<sponsors::Model> for SponsorSummaryDto {
    fn from(model: sponsors::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
            logo_url: model.logo_url,
            description: model.description,
            website_url: model.website_url,
        }
    }
}

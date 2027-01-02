//! Sponsor organization response DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::models::sponsors;

/// JSON representation of a sponsor organization including standard audit columns.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorDto {
    /// Sponsor organization UUID.
    pub id: Uuid,
    /// Sponsor company/organization name.
    pub name: String,
    /// Optional logo URL.
    pub logo_url: Option<String>,
    /// Optional description.
    pub description: Option<String>,
    /// Optional website URL.
    pub website_url: Option<String>,
    /// Optional X (Twitter) profile URL.
    pub x_url: Option<String>,
    /// Optional LinkedIn profile/company URL.
    pub linkedin_url: Option<String>,
    /// Optional Instagram profile URL.
    pub instagram_url: Option<String>,
    /// Optional GitHub organization/profile URL.
    pub github_url: Option<String>,
    /// Optional Discord invite/server URL.
    pub discord_url: Option<String>,
    /// Optional Telegram group/channel URL.
    pub telegram_url: Option<String>,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<FixedOffset>,
    /// User UUID of the root `ADMIN` who created the sponsor organization.
    pub created_by: Uuid,
    /// Last update timestamp (UTC).
    pub updated_at: DateTime<FixedOffset>,
    /// User UUID of the root `ADMIN` who last updated the sponsor organization.
    pub updated_by: Option<Uuid>,
}

impl From<sponsors::Model> for SponsorDto {
    fn from(model: sponsors::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
            logo_url: model.logo_url,
            description: model.description,
            website_url: model.website_url,
            x_url: model.x_url,
            linkedin_url: model.linkedin_url,
            instagram_url: model.instagram_url,
            github_url: model.github_url,
            discord_url: model.discord_url,
            telegram_url: model.telegram_url,
            created_at: model.created_at,
            created_by: model.created_by,
            updated_at: model.updated_at,
            updated_by: model.updated_by,
        }
    }
}

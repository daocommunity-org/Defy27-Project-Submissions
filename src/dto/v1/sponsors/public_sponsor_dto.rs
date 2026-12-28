//! Public-safe sponsor organization DTO omitting internal audit columns.

use serde::Serialize;
use uuid::Uuid;

use crate::models::sponsors;

/// Public sponsor organization card returned by `/api/v1/sponsors`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSponsorDto {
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
}

impl From<sponsors::Model> for PublicSponsorDto {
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

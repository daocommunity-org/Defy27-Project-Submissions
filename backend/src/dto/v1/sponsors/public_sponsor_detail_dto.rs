//! Public sponsor detail response DTO including the sponsor's tracks and prizes.

use serde::Serialize;

use crate::dto::v1::sponsors::{PublicSponsorDto, PublicSponsorTrackDto};

/// Full public sponsor page returned by `GET /api/v1/sponsors/{sponsor_id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSponsorDetailDto {
    /// Core public sponsor organization fields.
    #[serde(flatten)]
    pub sponsor: PublicSponsorDto,
    /// Sponsor-backed tracks owned by this organization.
    pub tracks: Vec<PublicSponsorTrackDto>,
}

//! Resolves the embedded sponsor organization summary for `SPONSOR` profiles.

use sea_orm::{ConnectionTrait, DbErr};
use uuid::Uuid;

use crate::dto::v1::users::SponsorSummaryDto;
use crate::models::enums::PlatformRole;
use crate::repositories::sponsors as sponsors_repo;

/// Returns `Ok(Some(summary))` when `role == PlatformRole::Sponsor` and the linked sponsor org
/// exists, or `Ok(None)` for non-sponsor roles or missing sponsor records.
pub async fn resolve_sponsor_summary<C: ConnectionTrait>(
    db: &C,
    role: PlatformRole,
    sponsor_id: Option<Uuid>,
) -> Result<Option<SponsorSummaryDto>, DbErr> {
    if role != PlatformRole::Sponsor {
        return Ok(None);
    }
    let Some(id) = sponsor_id else {
        return Ok(None);
    };
    Ok(sponsors_repo::find_sponsor_by_id(db, id)
        .await?
        .map(SponsorSummaryDto::from))
}

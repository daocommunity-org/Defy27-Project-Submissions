//! Fetches a public-safe user profile by UUID (`GET /api/v1/users/{user_id}`).

use uuid::Uuid;

use crate::dto::v1::users::PublicProfileDto;
use crate::errors::{AppError, AppResult};
use crate::models::enums::PlatformRole;
use crate::repositories::auth as auth_repo;
use crate::services::v1::users::resolve_sponsor_summary;
use crate::state::AppState;

/// Returns a public-safe profile (without `email`) for any active, non-revoked user.
///
/// Fails closed with `404 NOT_FOUND` if the user is missing, disabled, revoked, in a corrupt
/// dual-role state, or a `SPONSOR` whose linked sponsor organization cannot be found.
pub async fn get_public_profile(state: &AppState, user_id: Uuid) -> AppResult<PublicProfileDto> {
    let not_found = || AppError::NotFound("user not found".to_string());

    let user = auth_repo::find_user_by_id(&state.db, user_id)
        .await?
        .filter(|u| u.disabled_at.is_none())
        .ok_or_else(not_found)?;

    let admin_entry = auth_repo::find_active_admin_by_user_id(&state.db, user.id).await?;
    let allowlist_entry = auth_repo::find_active_allowlist_by_user_id(&state.db, user.id).await?;

    let (role, sponsor_id) = match (admin_entry, allowlist_entry) {
        (Some(_), None) => (PlatformRole::Admin, None),
        (None, Some(entry)) => (entry.role, entry.sponsor_id),
        // Neither active (revoked) or both active (dual-role corruption) -> fail closed as 404.
        _ => return Err(not_found()),
    };

    let sponsor = resolve_sponsor_summary(&state.db, role, sponsor_id).await?;
    if role == PlatformRole::Sponsor && sponsor.is_none() {
        return Err(not_found());
    }

    Ok(PublicProfileDto {
        id: user.id,
        display_name: user.display_name,
        avatar_url: user.avatar_url,
        github_url: user.github_url,
        linkedin_url: user.linkedin_url,
        role,
        sponsor,
    })
}

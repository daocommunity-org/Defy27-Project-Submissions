//! Fetches the authenticated user's own profile (`GET /api/v1/users/me`).

use crate::dto::v1::users::MyProfileDto;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::services::v1::users::resolve_sponsor_summary;
use crate::state::AppState;

/// Returns the caller's profile, email, live role, and sponsor organization (when `SPONSOR`).
pub async fn get_my_profile(state: &AppState, auth: &AuthContext) -> AppResult<MyProfileDto> {
    let sponsor = resolve_sponsor_summary(&state.db, auth.role, auth.sponsor_id).await?;
    if auth.role == PlatformRole::Sponsor && sponsor.is_none() {
        return Err(AppError::Unauthenticated);
    }

    Ok(MyProfileDto {
        id: auth.user.id,
        email: auth.user.email.clone(),
        display_name: auth.user.display_name.clone(),
        avatar_url: auth.user.avatar_url.clone(),
        github_url: auth.user.github_url.clone(),
        linkedin_url: auth.user.linkedin_url.clone(),
        role: auth.role,
        sponsor,
        created_at: auth.user.created_at,
        updated_at: auth.user.updated_at,
    })
}

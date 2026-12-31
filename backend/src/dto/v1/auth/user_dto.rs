//! User profile DTO returned in `GET /api/v1/auth/me`.

use serde::Serialize;
use uuid::Uuid;

use crate::models::users;

/// Public/authenticated user profile projection.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    /// User UUID.
    pub id: Uuid,
    /// Normalized email address.
    pub email: String,
    /// Display name.
    pub display_name: String,
    /// Optional avatar URL.
    pub avatar_url: Option<String>,
    /// Optional GitHub URL.
    pub github_url: Option<String>,
    /// Optional LinkedIn URL.
    pub linkedin_url: Option<String>,
}

impl From<&users::Model> for UserDto {
    fn from(user: &users::Model) -> Self {
        Self {
            id: user.id,
            email: user.email.clone(),
            display_name: user.display_name.clone(),
            avatar_url: user.avatar_url.clone(),
            github_url: user.github_url.clone(),
            linkedin_url: user.linkedin_url.clone(),
        }
    }
}

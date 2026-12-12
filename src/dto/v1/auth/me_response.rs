//! Response body for `GET /api/v1/auth/me`.

use serde::Serialize;

use crate::dto::v1::auth::UserDto;
use crate::models::enums::PlatformRole;

/// Response body for `GET /api/v1/auth/me`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeResponse {
    /// Authenticated user profile.
    pub user: UserDto,
    /// Active platform role.
    pub role: PlatformRole,
}

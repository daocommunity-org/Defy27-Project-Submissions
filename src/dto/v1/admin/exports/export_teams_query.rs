//! Query parameters for `GET /api/v1/admin/exports/teams`.

use serde::Deserialize;
use validator::Validate;

/// Filter parameters for downloading the full teams CSV (`OC` / `ADMIN`).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExportTeamsQuery {
    /// Optional search substring matching team name, join code, or any member email/display name (`<= 200` chars).
    #[validate(length(max = 200, message = "Must be at most 200 characters"))]
    pub q: Option<String>,
    /// Optional minimum member count filter (`1..=20`, inclusive).
    #[validate(range(min = 1, max = 20, message = "Must be between 1 and 20"))]
    pub min_members: Option<u64>,
    /// Optional maximum member count filter (`1..=20`, inclusive).
    #[validate(range(min = 1, max = 20, message = "Must be between 1 and 20"))]
    pub max_members: Option<u64>,
    /// Optional filter matching teams inside (`true`) or outside (`false`) `[minTeamSize, maxTeamSize]`.
    pub valid_size: Option<bool>,
}

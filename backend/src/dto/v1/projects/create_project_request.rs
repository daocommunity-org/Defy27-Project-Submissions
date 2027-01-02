//! Request body for `POST /api/v1/projects`.

use serde::Deserialize;
use validator::Validate;

/// Creates the team's single project draft (optional initial name).
#[derive(Debug, Default, Deserialize, Validate)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateProjectRequest {
    /// Optional initial project name (`1..=80` chars after trimming; validated post-trim in service).
    pub name: Option<String>,
}

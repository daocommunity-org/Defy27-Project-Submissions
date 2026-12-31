//! Gallery image item stored in `projects.gallery_images`.

use serde::{Deserialize, Serialize};

/// Screenshot item displayed in the project's gallery (R2/CDN HTTPS URL + optional caption).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GalleryImageDto {
    /// Uploaded image HTTPS URL.
    pub url: String,
    /// Optional image caption (`<= 200` chars).
    #[serde(default)]
    pub caption: Option<String>,
}

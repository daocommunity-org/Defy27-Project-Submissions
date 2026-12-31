//! Strict Google Drive / Google Slides HTTPS URL validator for pitch decks.

use openidconnect::url::Url;

use crate::utils::validation::validate_https_url;

/// Validates that `raw` is an HTTPS Google Drive (`drive.google.com`) or Google Slides
/// (`docs.google.com/presentation/...`) URL.
pub fn validate_google_drive_url(raw: &str) -> Result<String, &'static str> {
    let checked = validate_https_url(raw)?;
    let parsed = Url::parse(&checked).map_err(|_| "Must be a valid Google Drive HTTPS URL")?;
    if parsed.port().is_some() {
        return Err("Pitch deck URL must not specify a custom port");
    }
    let host = parsed
        .host_str()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    let allowed = match host.as_str() {
        "drive.google.com" => true,
        "docs.google.com" => parsed.path().starts_with("/presentation/"),
        _ => false,
    };

    if !allowed {
        return Err(
            "Pitch deck URL must be a public Google Drive (drive.google.com) or Google Slides link",
        );
    }

    Ok(checked)
}

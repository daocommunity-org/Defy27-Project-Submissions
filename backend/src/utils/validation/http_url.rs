//! Validates optional `http://` or `https://` URLs for sponsor metadata.

use openidconnect::url::Url;

const MAX_URL_LEN: usize = 2048;

/// Validates that `raw` is a non-empty `http://` or `https://` URL with a host, no control
/// characters, no embedded credentials, and length `<= 2048`.
pub fn validate_http_url(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_URL_LEN {
        return Err("URL must be between 1 and 2048 characters");
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL must not contain whitespace or control characters");
    }
    let parsed = Url::parse(trimmed).map_err(|_| "Must be a valid http:// or https:// URL")?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("URL scheme must be http or https");
    }
    if parsed.host_str().is_none_or(str::is_empty) {
        return Err("URL must include a valid host");
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("URL must not contain embedded credentials");
    }
    Ok(trimmed.to_string())
}

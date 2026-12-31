//! Root handler for API v1.

/// Handles `GET /` and returns a plain-text root greeting.
pub async fn root_handler() -> &'static str {
    "Root Handler"
}

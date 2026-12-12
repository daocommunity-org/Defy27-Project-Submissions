//! Returns the session cookie name.

/// Returns `__Host-hackathon_session` when `secure = true`, or `hackathon_session` in local HTTP dev.
pub fn session_cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Host-hackathon_session"
    } else {
        "hackathon_session"
    }
}

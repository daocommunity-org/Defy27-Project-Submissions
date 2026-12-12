//! Returns the OAuth browser-binding cookie name.

/// Returns `__Host-oauth_bind` when `secure = true`, or `oauth_bind` in local HTTP dev.
pub fn oauth_bind_cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Host-oauth_bind"
    } else {
        "oauth_bind"
    }
}

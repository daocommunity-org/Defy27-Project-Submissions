//! Builds an `HttpOnly`, `SameSite=Lax`, `Path=/` cookie.

use axum_extra::extract::cookie::{Cookie, SameSite};

/// Builds an `HttpOnly`, `SameSite=Lax`, `Path=/` cookie.
pub fn build_cookie(name: &str, value: &str, max_age_secs: i64, secure: bool) -> Cookie<'static> {
    Cookie::build((name.to_string(), value.to_string()))
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(time::Duration::seconds(max_age_secs))
        .build()
}

# Auth Cookie Utils (`src/utils/auth/cookies/`)

One-function-per-file cookie helpers re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`session_name.rs`](./session_name.rs) | `pub fn session_cookie_name(secure: bool) -> &'static str` | Returns `"__Host-hackathon_session"` when `secure = true`, or `"hackathon_session"` for local HTTP |
| [`oauth_bind_name.rs`](./oauth_bind_name.rs) | `pub fn oauth_bind_cookie_name(secure: bool) -> &'static str` | Returns `"__Host-oauth_bind"` when `secure = true`, or `"oauth_bind"` for local HTTP |
| [`build.rs`](./build.rs) | `pub fn build_cookie(name: &str, value: &str, max_age_secs: i64, secure: bool) -> Cookie<'static>` | Builds an `HttpOnly`, `SameSite=Lax`, `Path=/` cookie with optional `Secure` and `Max-Age` |

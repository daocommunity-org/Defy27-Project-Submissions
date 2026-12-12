# API v1 Auth Handlers (`src/handlers/v1/auth/`)

Thin HTTP handlers delegating to `src/services/auth.rs` and returning `AppResult<impl IntoResponse>`.

| File | Function | Expects | Returns |
| :--- | :--- | :--- | :--- |
| [`google_start.rs`](./google_start.rs) | `google_start_handler` | `State<AppState>`, `CookieJar` | `302 Found` to Google OAuth + `oauth_bind` cookie (`Max-Age=600`), or `503` if OAuth unconfigured |
| [`google_callback.rs`](./google_callback.rs) | `google_callback_handler` | `Query<GoogleCallbackQuery>`, `oauth_bind` cookie | `303 See Other` to `<FRONTEND_ORIGIN>/<role>` + session cookie (`Max-Age=86400`), or `/login?error=ACCESS_DENIED\|LOGIN_FAILED` |
| [`me.rs`](./me.rs) | `me_handler` | `AuthContext` (session cookie) | `200 OK` `MeResponse` JSON (`user`, `role`) |
| [`csrf.rs`](./csrf.rs) | `csrf_handler` | `State<AppState>`, `AuthContext` | `200 OK` `CsrfResponse` JSON (`csrfToken`) |
| [`logout.rs`](./logout.rs) | `logout_handler` | `AuthContext`, `X-CSRF-Token`, `Origin`, `CookieJar` | `204 No Content` (revokes current session & clears cookie) |
| [`logout_all.rs`](./logout_all.rs) | `logout_all_handler` | `AuthContext`, `X-CSRF-Token`, `Origin`, `CookieJar` | `204 No Content` (revokes all user sessions & clears cookie) |

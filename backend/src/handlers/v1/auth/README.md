# API v1 Auth Handlers (`src/handlers/v1/auth/`)

Thin HTTP handlers delegating to [`src/services/v1/auth/`](../../../services/v1/auth/README.md) (powered by `openidconnect` discovery cached on `AppState::google_client()`) and returning `AppResult<impl IntoResponse>`.

| File | Function | Expects | Returns |
| :--- | :--- | :--- | :--- |
| [`google_start.rs`](./google_start.rs) | `google_start_handler` | `State<AppState>`, `CookieJar` | `302 Found` to Google OIDC + `oauth_bind` cookie (`Max-Age=600`), or `503` if OAuth unconfigured/unavailable |
| [`google_callback.rs`](./google_callback.rs) | `google_callback_handler` | `State<AppState>`, `CookieJar`, `Query<GoogleCallbackQuery>` | `303 See Other` to `<FRONTEND_ORIGIN>/<role>` + session cookie (`Max-Age=86400`), or `/login?error=ACCESS_DENIED\|LOGIN_FAILED` |
| [`me.rs`](./me.rs) | `me_handler` | `AuthContext` (session cookie) | `200 OK` `MeResponse` JSON (`user`, `role`) |
| [`csrf.rs`](./csrf.rs) | `csrf_handler` | `State<AppState>`, `AuthContext` | `200 OK` `CsrfResponse` JSON (`csrfToken`) |
| [`logout.rs`](./logout.rs) | `logout_handler` | `State<AppState>`, `AuthContext`, `CookieJar` (`require_csrf_middleware` validates CSRF & Origin) | `204 No Content`, `Cache-Control: no-store` (revokes current session & clears cookie) |
| [`logout_all.rs`](./logout_all.rs) | `logout_all_handler` | `State<AppState>`, `AuthContext`, `CookieJar` (`require_csrf_middleware` validates CSRF & Origin) | `204 No Content`, `Cache-Control: no-store` (revokes all user sessions & clears cookie) |

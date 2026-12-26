# Config (`src/config/`)

Typed application configuration loaded from environment variables (and `.env` locally).

## Files

- [`mod.rs`](./mod.rs) — Lean module entry re-exporting `AppEnv` and `Config`.
- [`app_env.rs`](./app_env.rs) — Defines `AppEnv` (`Development` / `Production`, defaulting to `Production`).
- [`settings.rs`](./settings.rs) — Defines `Config` (with redacted `Debug` impl) and `Config::from_env()`.

## `Config` Struct

| Field | Env Var | Type | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `app_env` | `APP_ENV` | `AppEnv` | `production` | Fail-closed error redaction mode (`production` vs `development`) |
| `database_url` | `DATABASE_URL` | `String` | *(required)* | PostgreSQL connection URL for SeaORM (redacted in `Debug`) |
| `host` | `HOST` | `String` | `"0.0.0.0"` | Server bind address |
| `port` | `PORT` | `u16` | `3000` | Server bind port |
| `google_client_id` | `GOOGLE_CLIENT_ID` | `String` | `""` | Google OAuth 2.0 Client ID |
| `google_client_secret` | `GOOGLE_CLIENT_SECRET` | `String` | `""` | Google OAuth 2.0 Client Secret (redacted in `Debug`) |
| `google_redirect_uri` | `GOOGLE_REDIRECT_URI` | `String` | `"http://localhost:3000/api/v1/auth/google/callback"` | OAuth callback URL registered in Google Cloud Console |
| `frontend_origin` | `FRONTEND_ORIGIN` | `String` | `"http://localhost:5173"` | Trusted `http://`/`https://` frontend origin for redirects, CORS, & CSRF checks |
| `oauth_pkce_key` | `OAUTH_PKCE_KEY` | `String` | dev fallback | Secret hashed (SHA-256) into an AES-256-GCM key for PKCE verifiers (redacted in `Debug`) |
| `cookie_secure` | `COOKIE_SECURE` | `bool` | `true` | Sets `Secure` + `__Host-` cookie prefix in production; set `false` for local HTTP |

## `Config::from_env()`

- **Signature**: `pub fn from_env() -> Self`
- **Behavior**:
  1. Calls `dotenvy::dotenv().ok()` so `.env` is loaded in local dev without failing in production environments where `.env` is absent.
  2. Calls `envy::from_env::<Config>()` to deserialize uppercase environment variables into `Config`.
  3. Parses and validates `FRONTEND_ORIGIN` via `openidconnect::url::Url` as a bare `http://` or `https://` origin (non-empty host, no userinfo, no subpath beyond `/`, no query/fragment, no whitespace/control chars).
  4. Panics if `APP_ENV=production` and `COOKIE_SECURE=false`.
  5. Panics if `(COOKIE_SECURE=true || APP_ENV=production)` while `OAUTH_PKCE_KEY` (trimmed) is empty, shorter than 32 chars, or still the insecure development default.

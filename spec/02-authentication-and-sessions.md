# 02 — Authentication and Sessions

## 1. Authentication Strategy

- **OAuth-Only:** Google OpenID Connect (OAuth 2.0 Authorization Code flow with PKCE and OIDC `nonce`) is the sole initial identity provider.
- **No Alternate Auth:** No passwords, OTPs, magic links, public registration, or user-supplied email/role login parameters exist.
- **Two-Stage Gate:** Google verifies ownership of the email address; the backend separately verifies persisted allowlist authorization (`admin_login_allowlist` or `event_access`) before creating any user, identity, or session.

### Required Login Authorization per Role

| Role | Required Persisted Authorization |
|---|---|
| `PARTICIPANT` | Active `event_access` row for the active event with `role = PARTICIPANT` |
| `SPONSOR` | Active `event_access` row for the active event with `role = SPONSOR` **and** ≥1 `sponsor_staff` assignment |
| `OC` | Active `event_access` row for the active event with `role = OC` |
| `ADMIN` | Active singleton `admin_login_allowlist` row (`revoked_at IS NULL`) |

---

## 2. Cookies & Security Attributes

### 2.1 Session Cookie (`__Host-hackathon_session`)

| Attribute | Value | Rationale |
|---|---|---|
| Name | `__Host-hackathon_session` | `__Host-` prefix enforces `Secure`, `Path=/`, and host-only binding (no `Domain`). |
| Value | Opaque random token (≥32 bytes, base64url/hex) | Only the SHA-256 hash (`token_hash`) is stored in `sessions`. Never a JWT or client-readable claim. |
| `HttpOnly` | `true` | Prevents JavaScript access (`document.cookie`) and XSS token theft. |
| `Secure` | `true` | Transmitted over HTTPS only (local dev uses isolated dev configuration). |
| `SameSite` | `Lax` | Allows top-level OAuth/link navigation while blocking cross-site `POST`/`PUT`/`PATCH`/`DELETE` cookie transmission. |
| `Path` | `/` | Valid across all `/api/v1` endpoints. |
| `Domain` | *Omitted* | Required by `__Host-` prefix; binds strictly to the API origin host. |
| `Max-Age` / Lifetime | `86400` (24 hours, absolute) | No sliding extension in MVP. |

### 2.2 OAuth Correlation Cookie (`__Host-oauth_bind`)

| Attribute | Value | Rationale |
|---|---|---|
| Name | `__Host-oauth_bind` | Binds the OAuth callback to the exact browser that initiated `/auth/google/start`. |
| Value | Random secret (≥32 bytes) | Only its hash (`browser_binding_hash`) is stored in `oauth_login_attempts`. |
| `HttpOnly` | `true` | Inaccessible to client scripts. |
| `Secure` | `true` | HTTPS only. |
| `SameSite` | `Lax` | Must survive the top-level `302` redirect back from Google's authorization server. |
| `Path` | `/api/v1/auth/google/callback` (or `/`) | Scoped narrowly; cleared immediately upon callback completion or failure. |
| `Max-Age` | `300`–`600` (5–10 minutes) | Matches `oauth_login_attempts.expires_at`. |

---

## 3. CSRF Protection

All unsafe (`POST`, `PUT`, `PATCH`, `DELETE`) cookie-authenticated requests (including `POST /auth/logout` and `POST /auth/logout-all`) require:
1. **CSRF Header:** `X-CSRF-Token: <token>` whose hash matches `sessions.csrf_hash` for the active session.
2. **Origin Verification:** `Origin` (or `Referer` fallback if `Origin` is absent) must match the configured trusted frontend origin(s).
3. **Token Rotation:** `GET /auth/csrf` atomically rotates `sessions.csrf_hash` and returns the new token with `Cache-Control: no-store`. The frontend coordinates token updates across tabs.
4. **Exception:** `GET /auth/google/callback` uses `state` + `__Host-oauth_bind` browser correlation, not `X-CSRF-Token`.

---

## 4. OAuth 2.0 / OIDC Sign-In Sequence

1. **Start (`GET /api/v1/auth/google/start`):**
   - Rate-limited by IP.
   - Generates cryptographically random `state`, `nonce`, `pkce_verifier`, and `browser_binding` secret.
   - Persists `oauth_login_attempts` row (`state_hash`, `browser_binding_hash`, `nonce_hash`, AEAD-encrypted `pkce_ciphertext`, `expires_at`).
   - Sets `__Host-oauth_bind` cookie and returns `302 Found` to Google's authorization endpoint with `scope=openid email profile`, `response_type=code`, `state`, `nonce`, `code_challenge` (`S256`), and server-configured `redirect_uri`. No `offline` access requested.
2. **Callback (`GET /api/v1/auth/google/callback`):**
   - Rate-limited by IP.
   - Requires matching `state` query param and `__Host-oauth_bind` cookie.
   - **Atomic Consumption:** Inside a DB transaction, atomically claims the `oauth_login_attempts` row (`consumed_at IS NULL AND expires_at > now()`) before contacting Google. Rejects expired, missing, or replayed attempts.
   - **Token Exchange & Verification (outside DB tx):** Exchanges `code` + decrypted `pkce_verifier` with Google server-side. Verifies ID token signature against Google JWKS, `iss`, `aud`, `exp`, `nonce` (against `nonce_hash`), and `email_verified === true`. Never trusts query/body emails.
   - **Allowlist Gate (inside DB tx):** Normalizes verified email (`trim().toLowerCase()`, no dot/plus rewriting). Locks matching `admin_login_allowlist` or active-event `event_access` row. Checks active status, account `disabled_at IS NULL`, role, and `sponsor_staff` (if `SPONSOR`).
   - **No Match:** Clears correlation cookie and redirects (`303 See Other`) to frontend with generic error `?error=ACCESS_DENIED` (never exposes whether email exists or its role). **Zero rows created in `users`, `identities`, or `sessions`.**
   - **Identity Binding:** Resolves user by `(issuer, subject)` in `identities`. On first authorized login, creates `users` + `identities` and binds `user_id` on the allowlist row atomically. Existing identity must match stored verified email and bound user; conflicts or changed emails are rejected (`LOGIN_FAILED`) pending audited admin recovery.
   - **Session Issuance:** Generates ≥32-byte opaque session token + CSRF token, stores hashes in `sessions`, commits transaction, discards Google tokens, clears `__Host-oauth_bind`, sets `__Host-hackathon_session`, and returns `303 See Other` to the role-specific dashboard.

---

## 5. Auth & Profile Endpoints

### 5.1 `GET /api/v1/auth/google/start`
- **Access:** Public (unauthenticated)
- **Query Params:** Optional `returnTo` (validated strictly against server allowlist of relative paths; arbitrary URLs rejected with `400`).
- **Response (`302 Found`):**
  - Headers: `Location: https://accounts.google.com/o/oauth2/v2/auth?...`, `Set-Cookie: __Host-oauth_bind=...; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=600`, `Cache-Control: no-store`.

### 5.2 `GET /api/v1/auth/google/callback`
- **Access:** Public (OAuth callback)
- **Headers:** `Cookie: __Host-oauth_bind=...`
- **Query Params:** `code`, `state` (or `error` from Google).
- **Response (`303 See Other`):**
  - Success: `Location: <frontend_origin>/<role-dashboard>`, `Set-Cookie: __Host-hackathon_session=...; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=86400`, `Set-Cookie: __Host-oauth_bind=; Max-Age=0; ...`, `Cache-Control: no-store`.
  - Denied/Failed: `Location: <frontend_origin>/login?error=ACCESS_DENIED` (or `LOGIN_FAILED`), clears `__Host-oauth_bind`, no session cookie set.

### 5.3 `GET /api/v1/auth/me`
- **Access:** Signed in (any active role)
- **Headers:** `Cookie: __Host-hackathon_session=...`
- **Response (`200 OK`):**
  - Headers: `Cache-Control: no-store`
  ```json
  {
    "user": {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "email": "alice@example.com",
      "displayName": "Alice Builder",
      "avatarUrl": "https://lh3.googleusercontent.com/...",
      "githubUrl": "https://github.com/alice",
      "linkedinUrl": null
    },
    "role": "PARTICIPANT",
    "eventId": "660e8400-e29b-41d4-a716-446655440001",
    "team": {
      "id": "770e8400-e29b-41d4-a716-446655440002",
      "role": "LEADER"
    },
    "sponsorIds": []
  }
  ```
  *(Note: `eventId` may be `null` for `ADMIN` before an event is created/activated. `team` is `null` if not in a team.)*
- **Errors:** `401 UNAUTHENTICATED` (clears invalid/expired/revoked session cookie).

### 5.4 `GET /api/v1/auth/csrf`
- **Access:** Signed in
- **Headers:** `Cookie: __Host-hackathon_session=...`
- **Response (`200 OK`):**
  - Headers: `Cache-Control: no-store`
  ```json
  {
    "csrfToken": "r9K2mP7xQ4vL8nZ1wT6yB3cF5hJ0dS8a"
  }
  ```

### 5.5 `POST /api/v1/auth/logout`
- **Access:** Signed in
- **Headers:** `Cookie: __Host-hackathon_session=...`, `X-CSRF-Token: <token>`, `Origin: <trusted-origin>`
- **Response (`204 No Content`):**
  - Revokes current session (`revoked_at = now()`).
  - Headers: `Set-Cookie: __Host-hackathon_session=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0`.

### 5.6 `POST /api/v1/auth/logout-all`
- **Access:** Signed in
- **Headers:** `Cookie: __Host-hackathon_session=...`, `X-CSRF-Token: <token>`, `Origin: <trusted-origin>`
- **Response (`204 No Content`):**
  - Revokes all active sessions for `user_id`.
  - Headers: `Set-Cookie: __Host-hackathon_session=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0`.

### 5.7 `PATCH /api/v1/users/me`
- **Access:** Signed in
- **Headers:** `Cookie: __Host-hackathon_session=...`, `X-CSRF-Token: <token>`, `Origin: <trusted-origin>`, `Content-Type: application/json`
- **Request Body:** (`deny_unknown_fields`; email and role are **immutable** and rejected if supplied; explicit `null` clears optional fields)
  ```json
  {
    "displayName": "Alice B.",
    "avatarUrl": "https://example.com/avatar.png",
    "githubUrl": "https://github.com/alice",
    "linkedinUrl": null
  }
  ```
  - `displayName`: 1–100 chars, trimmed, nonblank.
  - `avatarUrl`, `githubUrl`, `linkedinUrl`: optional HTTPS URLs (max 2,048 chars) or `null`.
- **Response (`200 OK`):** Returns updated `user` object.
- **Errors:** `400`, `401`, `403`, `422 VALIDATION_FAILED`.

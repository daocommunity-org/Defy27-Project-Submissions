# API Reference (`v1`)

Complete reference for all implemented `project_submission` HTTP endpoints, authentication, pagination, input limits, and error envelopes.

---

## Base URL & Security Conventions

- **API prefix**: `/api/v1` (root `/` and `/health` are also mounted at top level for probes).
- **Session cookie**:
  - Production (`COOKIE_SECURE=true`, default): `__Host-hackathon_session` (`HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`).
  - Local HTTP (`COOKIE_SECURE=false`): `hackathon_session`.
- **CSRF protection (all unsafe state-changing routes)**:
  - Fetch a token via `GET /api/v1/auth/csrf`.
  - Send `X-CSRF-Token: <token>` **and** a trusted `Origin` (or `Referer`) matching `FRONTEND_ORIGIN`.
- **Standard response headers**:
  - `X-Request-Id` (validated single ASCII `[A-Za-z0-9-]` `<= 64` bytes or server-generated UUID v4).
  - `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`.
  - `Cache-Control: no-store` on all `/api/v1/admin/*` and session-mutating responses.
- **CORS**: Strict allowlist for `FRONTEND_ORIGIN` with credentials enabled.
- **Timeout**: `30s` global request timeout (`408 REQUEST_TIMEOUT`).
- **Unknown JSON/query fields**: Rejected with `400 BAD_REQUEST` (`#[serde(deny_unknown_fields)]`).

---

## Standard Error Envelope

All error responses (`4xx`/`5xx`, including bare `404`/`405`/`408`/`413`) return JSON:

```json
{
  "error": {
    "code": "VALIDATION_FAILED",
    "message": "Request validation failed",
    "fields": [
      {
        "path": "q",
        "code": "length",
        "message": "Must be at most 200 characters"
      }
    ],
    "requestId": "9f8c2a1b-4d3e-4f5a-8b6c-1d2e3f4a5b6c"
  }
}
```

- `APP_ENV=production` (default, fail-closed): generic safe `message` (never leaks SQL, parse internals, stack traces, or exact CSRF/auth failure reasons).
- `APP_ENV=development`: diagnostic `message` for local debugging.
- `fields` is omitted when empty.

---

## Pagination Standard

Every collection/list endpoint is paginated via query parameters and returns `{ "items": [...], "pagination": { ... } }`:

| Query Param | Type | Default | Limits | Description |
| :--- | :--- | :--- | :--- | :--- |
| `page` | integer (`u64`) | `1` | `>= 1`, `(page - 1) * limit <= i64::MAX` | 1-based page index |
| `limit` | integer (`u64`) | `25` | `1..=100` | Items returned per page |
| `q` | string | omitted | `<= 200` chars | Escaped case-insensitive substring search |

```json
{
  "items": [],
  "pagination": {
    "page": 1,
    "limit": 25,
    "totalItems": 0,
    "totalPages": 0,
    "hasNext": false,
    "hasPrevious": false
  }
}
```

---

## Input & Request Body Limits

### Request Body Size Limits (`backend/src/middleware/http/body_limits.rs`)

Requests exceeding the limit via `Content-Length` on standard routes (or exceeding the outer `52 MiB` ceiling) are rejected upfront with `413 PAYLOAD_TOO_LARGE` before auth/CSRF. On `/api/v1/media/images`, `Content-Length` between `6 MiB` and `52 MiB` hits auth/CSRF (`401`/`403`) before the `6 MiB` route limit. Chunked/streaming bodies (no `Content-Length`) are rejected with `413 PAYLOAD_TOO_LARGE` when consumed by `ValidatedJson<T>` or `extract_multipart_file` on authenticated write routes; body-less `POST` routes (`logout`, `logout-all`) never consume the request body and drop unread chunked bodies without buffering.

| Tier | Constant | Limit | Routes |
| :--- | :--- | :--- | :--- |
| Video uploads | `MAX_VIDEO_UPLOAD_BODY_BYTES` | `52 MiB` | `POST /api/v1/media/videos` (wraps `50 MiB` decoded file cap) |
| Image uploads | `MAX_IMAGE_UPLOAD_BODY_BYTES` | `6 MiB` | `POST /api/v1/media/images` (wraps `5 MiB` decoded file cap) |
| Global ceiling | `MAX_GLOBAL_BODY_BYTES` | `1 MiB` | All standard (non-media) routes |
| Bulk import | `MAX_BULK_IMPORT_BODY_BYTES` | `512 KiB` | `POST /api/v1/admin/access/import` |
| Event settings & project drafts | `MAX_EVENT_BODY_BYTES` | `256 KiB` | `PATCH /api/v1/admin/event`, `POST /api/v1/projects`, `PATCH /api/v1/projects/me` (headroom for rich Markdown JSON) |
| Standard JSON writes | `MAX_JSON_BODY_BYTES` | `64 KiB` | `PATCH /api/v1/users/me`, `POST /api/v1/teams`, `POST /api/v1/teams/join`, `PATCH /api/v1/teams/{team_id}`, `POST /api/v1/projects/me/submit`, `POST /api/v1/admin/projects/{project_id}/awards`, `POST /api/v1/admin/projects/{project_id}/disqualify`, `POST /api/v1/admin/projects/{project_id}/reinstate`, `POST /api/v1/admin/tracks`, `PATCH /api/v1/admin/tracks/{track_id}`, `POST /api/v1/admin/tracks/{track_id}/prizes`, `PATCH /api/v1/admin/tracks/{track_id}/prizes/{prize_id}`, `POST /api/v1/admin/sponsors`, `PATCH /api/v1/admin/sponsors/{sponsor_id}`, `POST /api/v1/admin/access`, `PATCH /api/v1/admin/access/{access_id}`, `PATCH /api/v1/admin/access/{access_id}/email`, `POST /api/v1/admin/access/{access_id}/revoke`, `POST /api/v1/admin/access/{access_id}/restore` |
| Body-less `POST`/`DELETE` actions | `MAX_EMPTY_POST_BODY_BYTES` | `4 KiB` | `POST /api/v1/auth/logout`, `POST /api/v1/auth/logout-all`, `POST /api/v1/teams/leave`, `DELETE /api/v1/teams/{team_id}`, `DELETE /api/v1/teams/{team_id}/members/{user_id}`, `DELETE /api/v1/admin/projects/{project_id}/awards/{prize_id}`, `DELETE /api/v1/admin/tracks/{track_id}`, `DELETE /api/v1/admin/tracks/{track_id}/prizes/{prize_id}` |

### Per-Field Validation Caps

| Field | Endpoints | Limit / Rule |
| :--- | :--- | :--- |
| `q` | `GET /api/v1/admin/sponsors`, `GET /api/v1/admin/access` | Max `200` chars |
| `page` | `GET /api/v1/admin/sponsors`, `GET /api/v1/admin/access` | `>= 1`, `i64`-safe SQL `OFFSET` |
| `limit` | `GET /api/v1/admin/sponsors`, `GET /api/v1/admin/access` | `1..=100` |
| `name` | `POST`/`PATCH /api/v1/admin/sponsors` | `1..=120` chars (trimmed) |
| `logoUrl` / `websiteUrl` | `POST`/`PATCH /api/v1/admin/sponsors` | Optional `http://`/`https://`, max `2048` bytes, no credentials/whitespace/control chars |
| `description` | `POST`/`PATCH /api/v1/admin/sponsors` | Optional, max `2000` chars |
| `email` | `POST /api/v1/admin/access`, `PATCH /api/v1/admin/access/{access_id}/email` | Valid email, max `254` chars |
| `emails` | `POST /api/v1/admin/access/import` | `1..=1000` items; each invalid if `> 254` chars or malformed (echoed output truncated to `254` chars) |
| `reason` | `PATCH .../email`, `PATCH .../{access_id}`, `POST .../revoke`, `POST .../restore` | `1..=500` chars (trimmed non-empty) |
| `code` / `state` | `GET /api/v1/auth/google/callback` | `1..=2048` bytes (`code`), `1..=512` bytes (`state`) |
| `name` / `timezone` / `rulesVersion` / `rulesMarkdown` | `PATCH /api/v1/admin/event` | `name`: `1..=120`, `timezone`: `1..=64`, `rulesVersion`: `1..=40` (trimmed non-empty), `rulesMarkdown`: `<= 50000` chars; all reject NUL bytes (`\0`) |
| `minTeamSize` / `maxTeamSize` | `PATCH /api/v1/admin/event` | `1..=20`, `minTeamSize <= maxTeamSize` (defaults: `min=4`, `max=6`) |
| `startAt` / `endAt` / `showcaseReleaseAt` | `PATCH /api/v1/admin/event` | All 3 required on initial creation; `startAt < endAt <= showcaseReleaseAt` |
| `file` (image) | `POST /api/v1/media/images` | Multipart single field `"file"`, `<= 5 MiB`, verified PNG/JPEG/WebP magic bytes (rejects SVG/HTML/GIF/executables) |
| `file` (video) | `POST /api/v1/media/videos` | Multipart single field `"file"`, `<= 50 MiB`, verified MP4 (`ftyp` brand allowlist)/WebM magic bytes |
| `name` (team) | `POST /api/v1/teams`, `PATCH /api/v1/teams/{team_id}` | `1..=80` chars (trimmed non-empty, case-insensitive unique, no `\0`) |
| `joinCode` | `POST /api/v1/teams/join` | `1..=32` chars (trimmed, uppercased, no `\0`) |
| `minMembers` / `maxMembers` | `GET /api/v1/admin/teams` | `1..=20`, `minMembers <= maxMembers` |
| `displayName` | `PATCH /api/v1/users/me` | `1..=100` chars (trimmed non-empty, no `\0`) |
| `avatarUrl` / `githubUrl` / `linkedinUrl` | `PATCH /api/v1/users/me` | Optional `http://`/`https://`, max `2048` bytes, no credentials/whitespace/control chars (`null` or blank clears) |
| `name` (track) | `POST`/`PATCH /api/v1/admin/tracks` | `1..=120` chars (trimmed non-empty, case-insensitive unique, no `\0`) |
| `kind` / `sponsorId` | `POST`/`PATCH /api/v1/admin/tracks` | `MAIN` => `sponsorId` omitted/`null`; `SPONSOR` => existing `sponsorId` required (`422`/`404`) |
| `prizeName` / `prize` | `POST`/`PATCH /api/v1/admin/tracks/{track_id}/prizes*` | `prizeName`: `1..=120` (unique per track), `prize`: `1..=200` reward string (trimmed, no `\0`) |
| `description` (track / prize) | `POST`/`PATCH /api/v1/admin/tracks*` | Optional, max `2000` chars (track) / `1000` chars (prize), no `\0` (`null`/blank clears on `PATCH`) |
| `displayOrder` | `POST`/`PATCH /api/v1/admin/tracks*` | `0..=10000` (default `0`, ascending sort) |

---

## Endpoints

### System

#### `GET /` and `GET /api/v1`

- **Access**: Public
- **Response**: `200 OK` (`text/plain; charset=utf-8`), `"Root Handler"`

#### `GET /health` and `GET /api/v1/health`

- **Access**: Public
- **Response**: `200 OK` (`{"status":"ok","database":"connected"}`) or `503 Service Unavailable`

---

### Auth & Sessions (`/api/v1/auth`)

#### `GET /api/v1/auth/google/start`

- **Access**: Public
- **Response**: `302 Found` redirect to Google OIDC + `__Host-oauth_bind` cookie (`COOKIE_SECURE=true`, `Secure`) or `oauth_bind` (`COOKIE_SECURE=false`), with `HttpOnly`, `SameSite=Lax`, `Path=/`, `Max-Age=600`, or `503` if OAuth is unconfigured.

#### `GET /api/v1/auth/google/callback`

- **Access**: Public (requires valid `oauth_bind` cookie + matching `state`)
- **Query Params**: `code` (`1..=2048` bytes), `state` (`1..=512` bytes), or `error`
- **Response**: `303 See Other` to `<FRONTEND_ORIGIN>/<role>` with session cookie, or `<FRONTEND_ORIGIN>/login?error=ACCESS_DENIED|LOGIN_FAILED` (clears `oauth_bind`).

#### `GET /api/v1/auth/me`

- **Access**: Authenticated (`PARTICIPANT`, `SPONSOR`, `OC`, `ADMIN`)
- **Response (`200 OK`)**:

  ```json
  {
    "user": {
      "id": "uuid",
      "email": "alice@example.com",
      "displayName": "Alice",
      "avatarUrl": "https://..."
    },
    "role": "SPONSOR",
    "sponsorId": "uuid"
  }
  ```

  *(`sponsorId` is omitted for non-`SPONSOR` roles.)*

#### `GET /api/v1/auth/csrf`

- **Access**: Authenticated
- **Response (`200 OK`)**: `{ "csrfToken": "<opaque-token>" }`

#### `POST /api/v1/auth/logout`

- **Access**: Authenticated + CSRF (`4 KiB` body limit)
- **Response**: `204 No Content`, `Cache-Control: no-store` (revokes current session and clears cookie)

#### `POST /api/v1/auth/logout-all`

- **Access**: Authenticated + CSRF (`4 KiB` body limit)
- **Response**: `204 No Content`, `Cache-Control: no-store` (revokes all sessions for the user and clears cookie)

---

### User Profiles (`/api/v1/users`)

All responses include `Cache-Control: no-store`.

#### `GET /api/v1/users/me`

- **Access**: Authenticated (`PARTICIPANT`, `SPONSOR`, `OC`, `ADMIN`)
- **Response (`200 OK`)**: `MyProfileDto` — includes private `email`, `displayName`, `avatarUrl`, `githubUrl`, `linkedinUrl`, `role`, `createdAt`, `updatedAt`, and full `sponsor` organization summary (`id`, `name`, `logoUrl`, `description`, `websiteUrl`) when `role == "SPONSOR"` (omitted for other roles). Fails closed with `401` if a sponsor user's organization is missing.

#### `PATCH /api/v1/users/me`

- **Access**: Authenticated (`PARTICIPANT`, `SPONSOR`, `OC`, `ADMIN`) + CSRF (`64 KiB` body limit)
- **Body**: Partial update (`deny_unknown_fields`; empty `{}` returns `422`):
  - `displayName`: optional `1..=100` trimmed non-empty string (no `\0`)
  - `avatarUrl` / `githubUrl` / `linkedinUrl`: optional nullable `http://`/`https://` URLs (`null` or blank clears; omitted leaves unchanged)
- **Behavior**: Locks the `users` row `FOR UPDATE`, re-verifies live role (and live sponsor org for `SPONSOR`) inside the DB transaction, updates `updatedAt`/`updatedBy`, and records `USER_PROFILE_UPDATED` in `audit_logs`.
- **Response**: `200 OK` `MyProfileDto`, `400`, `401`, `403`, `413`, or `422`.

#### `GET /api/v1/users/{user_id}`

- **Access**: Public (no authentication required)
- **Response (`200 OK`)**: `PublicProfileDto` (`id`, `displayName`, `avatarUrl`, `githubUrl`, `linkedinUrl`, `role`, and `sponsor` summary when `role == "SPONSOR"`). Omits private `email`, `disabledAt`, and actor UUIDs.
- **Errors**: `400 BAD_REQUEST` for invalid UUID; `404 NOT_FOUND` if the user is missing, disabled, revoked, in a dual-role-corrupt state, or a `SPONSOR` whose organization is missing.

---

### Event Settings (`/api/v1/event`, `/api/v1/admin/event`)

All responses include `Cache-Control: no-store`.

#### `GET /api/v1/event`

- **Access**: Public
- **Response (`200 OK`)**: `EventSettingsDto` (omits internal `createdBy`/`updatedBy` UUIDs; computes `serverNow`, `phase`, `submissionsOpen`, and `showcaseOpen` server-side), or `404 NOT_FOUND` if event settings have not been configured yet.

  ```json
  {
    "name": "Defy '27",
    "timezone": "Asia/Kolkata",
    "rulesVersion": "1.0",
    "rulesMarkdown": "",
    "startAt": "2026-12-27T10:00:00+00:00",
    "endAt": "2026-12-28T10:00:00+00:00",
    "showcaseReleaseAt": "2026-12-28T12:00:00+00:00",
    "minTeamSize": 4,
    "maxTeamSize": 6,
    "serverNow": "2026-12-26T18:00:00+00:00",
    "phase": "UPCOMING",
    "submissionsOpen": false,
    "showcaseOpen": false,
    "updatedAt": "2026-12-26T18:00:00+00:00"
  }
  ```

#### `PATCH /api/v1/admin/event`

- **Access**: Root `ADMIN` only + CSRF (`256 KiB` body limit)
- **Body**: Partial update (empty `{}` returns `422`). On initial creation, `startAt`, `endAt`, and `showcaseReleaseAt` are **mandatory**; optional fields default to `name = "Defy '27"`, `timezone = "Asia/Kolkata"`, `rulesVersion = "1.0"`, `rulesMarkdown = ""`, `minTeamSize = 4`, `maxTeamSize = 6`.
- **Invariants**: `startAt < endAt`, `showcaseReleaseAt >= endAt`, `1 <= minTeamSize <= maxTeamSize <= 20`.
- **Response**: `200 OK` `AdminEventSettingsDto` (flattens `EventSettingsDto` plus `createdAt`, `createdBy`, `updatedBy`), `400`, `401`, `403`, or `422`.

---

### Media Uploads (`/api/v1/media`)

Backend-proxied uploads backed by S3-compatible object storage (MinIO locally, Cloudflare R2 in production). Files are strictly verified by **magic bytes** — client `Content-Type` headers and filenames are ignored, and keys are server-generated UUIDs (`images/<user_id>/<uuid>.<ext>` or `videos/<user_id>/<uuid>.<ext>`). All responses include `Cache-Control: no-store`. In production, configure `X-Content-Type-Options: nosniff` on your Cloudflare R2 custom domain (Transform Rule / Worker).

#### `POST /api/v1/media/images`

- **Access**: Authenticated (any role) + CSRF (`6 MiB` multipart ceiling, `5 MiB` file cap)
- **Content-Type**: `multipart/form-data` with a single `"file"` field (PNG, JPEG, or WebP; WebP-only when `MEDIA_IMAGES_WEBP_ONLY=true`)
- **Response (`201 Created`)**: `{ "key": "images/<user>/<uuid>.png", "url": "https://...", "contentType": "image/png", "sizeBytes": 12345, "kind": "IMAGE" }` (or `400`, `401`, `403`, `413`, `422`, `503` if storage is unconfigured)

#### `POST /api/v1/media/videos`

- **Access**: Authenticated (any role) + CSRF (`52 MiB` multipart ceiling, `50 MiB` file cap)
- **Content-Type**: `multipart/form-data` with a single `"file"` field (MP4 or WebM)
- **Response (`201 Created`)**: `{ "key": "videos/<user>/<uuid>.mp4", "url": "https://...", "contentType": "video/mp4", "sizeBytes": 987654, "kind": "VIDEO" }` (or `400`, `401`, `403`, `413`, `422`, `503` if storage is unconfigured)

---

### Teams & Membership (`/api/v1/teams`, `/api/v1/admin/teams`)

All responses include `Cache-Control: no-store`. All participant write endpoints enforce `assert_event_window_open` (`startAt <= now < endAt`); reads (`GET /api/v1/teams/me`, `GET /api/v1/admin/teams*`) remain available after `endAt`.

#### `POST /api/v1/teams`

- **Access**: `PARTICIPANT` + CSRF (`64 KiB` body limit)
- **Body**: `{ "name": "Quantum Builders" }` (`1..=80` chars, case-insensitive unique)
- **Response (`201 Created`)**: `TeamDetailDto` (includes `joinCode` for the creator/leader, `memberCount`, `minTeamSize`, `maxTeamSize`, `meetsMinSize`, `members[]`), or `403`, `409`, `422`.

#### `GET /api/v1/teams/me`

- **Access**: `PARTICIPANT`
- **Response (`200 OK`)**: `TeamDetailDto` (`joinCode` is included **only** when the caller is the team leader), or `404` if not in a team.

#### `POST /api/v1/teams/join`

- **Access**: `PARTICIPANT` + CSRF (`64 KiB` body limit)
- **Body**: `{ "joinCode": "ABCD2345EF" }` (case-insensitive)
- **Response (`200 OK`)**: `TeamDetailDto` (`joinCode` omitted for non-leader), or `403`, `404` (invalid code), `409` (already in a team or team is full).

#### `POST /api/v1/teams/leave`

- **Access**: `PARTICIPANT` + CSRF (`4 KiB` body limit)
- **Behavior**: Non-leader leaves immediately unless the team has a `SUBMITTED` project and leaving would drop below `minTeamSize` (`409`). Solo leader disbands the team unless the team has a `SUBMITTED` project (`409`). Leader with remaining members gets `409` (must transfer leadership first).
- **Response**: `204 No Content`.

#### `PATCH /api/v1/teams/{team_id}`

- **Access**: `PARTICIPANT` (team leader only) + CSRF (`64 KiB` body limit)
- **Body**: Any non-empty subset of `{ "name": "...", "rotateJoinCode": true, "leaderId": "<uuid>" }`
- **Response (`200 OK`)**: `TeamDetailDto` (`joinCode` omitted if caller transferred leadership away).

#### `DELETE /api/v1/teams/{team_id}/members/{user_id}`

- **Access**: `PARTICIPANT` (team leader only) + CSRF (`4 KiB` body limit)
- **Behavior**: Removes another member from the team (`422` if targeting self; `409` if the team has a `SUBMITTED` project and removing would drop below `minTeamSize`).
- **Response**: `204 No Content`.

#### `DELETE /api/v1/teams/{team_id}`

- **Access**: `PARTICIPANT` (team leader only) + CSRF (`4 KiB` body limit)
- **Behavior**: Disbands the team and cascades all memberships (`409` if the team has a `SUBMITTED` project).
- **Response**: `204 No Content`.

#### `GET /api/v1/admin/teams`

- **Access**: `OC`, root `ADMIN`
- **Query Params**: `q` (`<= 200`, matches team name, join code, or any member email/display name), `minMembers` (`1..=20`), `maxMembers` (`1..=20`), `validSize` (`true|false`), `page` (default `1`), `limit` (`1..=100`, default `25`)
- **Response (`200 OK`)**: `{ "items": [AdminTeamDto], "pagination": PaginationDto }` (includes `joinCode`, all `members[]`, `memberCount`, `meetsMinSize`, `createdBy`, `updatedBy`).

#### `GET /api/v1/admin/teams/{team_id}`

- **Access**: `OC`, root `ADMIN`
- **Response (`200 OK`)**: `AdminTeamDto`, or `404`.

---

### Admin — Sponsor Organizations (`/api/v1/admin/sponsors`)

All responses include `Cache-Control: no-store`.

#### `GET /api/v1/admin/sponsors`

- **Access**: `OC`, `ADMIN`
- **Query Params**: `q` (`<= 200`), `page` (default `1`), `limit` (`1..=100`, default `25`)
- **Response (`200 OK`)**: `{ "items": [SponsorDto], "pagination": PaginationDto }`

#### `GET /api/v1/admin/sponsors/{sponsor_id}`

- **Access**: `OC`, `ADMIN`
- **Response**: `200 OK` `SponsorDto`, `400 BAD_REQUEST` (invalid UUID), or `404 NOT_FOUND`

#### `POST /api/v1/admin/sponsors`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**:

  ```json
  {
    "name": "Acme Corp",
    "logoUrl": "https://cdn.example.com/logo.png",
    "description": "Hackathon sponsor",
    "websiteUrl": "https://acme.example.com"
  }
  ```

  *(Only `name` is required.)*
- **Response**: `201 Created` `SponsorDto` (includes `createdAt`, `createdBy`, `updatedAt`, `updatedBy`)

#### `PATCH /api/v1/admin/sponsors/{sponsor_id}`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: Any subset of `name`, `logoUrl`, `description`, `websiteUrl` (explicit `null` clears optional fields; empty object returns `422`).
- **Response**: `200 OK` `SponsorDto`, `404`, `409` (duplicate name), or `422`

---

### Admin — Allowlist & Roles (`/api/v1/admin/access`)

All responses include `Cache-Control: no-store`.

#### `GET /api/v1/admin/access`

- **Access**: `OC`, `ADMIN` (`OC` never sees or filters `OC` rows -> `403` on `?role=OC`)
- **Query Params**: `q` (`<= 200`), `role` (`PARTICIPANT|SPONSOR|OC`), `status` (`ACTIVE|REVOKED`), `registered` (`true|false`), `sponsorId` (UUID), `page` (default `1`), `limit` (`1..=100`, default `25`)
- **Response (`200 OK`)**: `{ "items": [AccessEntryDto], "pagination": PaginationDto }`

#### `POST /api/v1/admin/access`

- **Access**: `OC` (`PARTICIPANT`, `SPONSOR`) or `ADMIN` (`PARTICIPANT`, `SPONSOR`, `OC`) + CSRF (`64 KiB` body limit)
- **Body**: `{ "email": "user@example.com", "role": "SPONSOR", "sponsorId": "<uuid>" }`
  - `SPONSOR` requires an existing `sponsorId` (`422` if omitted, `404` if missing).
  - Non-`SPONSOR` roles reject `sponsorId` (`422`).
  - `ADMIN` role is always rejected (`422`).
- **Response**: `201 Created` `AccessEntryDto`, `403`, `404`, `409` (duplicate or root admin email), or `422`

#### `POST /api/v1/admin/access/import`

- **Access**: `OC`, `ADMIN` + CSRF (`512 KiB` body limit)
- **Body**: `{ "emails": ["a@example.com"], "dryRun": false }` (`1..=1000` emails; `PARTICIPANT` role only)
- **Response (`200 OK`)**: `{ "dryRun": false, "counts": { ... }, "results": [{ "email": "...", "outcome": "CREATED|ALREADY_ACTIVE|DUPLICATE_INPUT|INVALID_EMAIL|REVOKED_EXISTS|ROLE_CONFLICT" }] }`

#### `PATCH /api/v1/admin/access/{access_id}/email`

- **Access**: `OC` (`PARTICIPANT`, `SPONSOR`) or `ADMIN` (any non-admin entry) + CSRF (`64 KiB` body limit)
- **Body**: `{ "email": "fixed@example.com", "reason": "Typo fix" }`
- **Rules**: Only works on **unbound** (`userId == null`) active entries (`409` if already registered, revoked, unchanged, or colliding).
- **Response**: `200 OK` `AccessEntryDto`

#### `PATCH /api/v1/admin/access/{access_id}`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "role": "SPONSOR", "sponsorId": "<uuid>", "reason": "Moved to sponsor" }`
- **Behavior**: Updates role/sponsor linkage and **immediately revokes** all active sessions for that entry.
- **Response**: `200 OK` `AccessEntryDto`

#### `POST /api/v1/admin/access/{access_id}/revoke`

- **Access**: `OC` (`PARTICIPANT`, `SPONSOR`) or `ADMIN` (any non-admin entry) + CSRF (`64 KiB` body limit)
- **Body**: `{ "reason": "Withdrew" }`
- **Behavior**: Soft-revokes (`revokedAt = now`) and **immediately revokes** all active sessions.
- **Response**: `200 OK` `AccessEntryDto`

#### `POST /api/v1/admin/access/{access_id}/restore`

- **Access**: `OC` (`PARTICIPANT`, `SPONSOR`) or `ADMIN` (any non-admin entry) + CSRF (`64 KiB` body limit)
- **Body**: `{ "reason": "Re-admitted" }`
- **Behavior**: Clears `revokedAt` (previously revoked sessions remain permanently invalid).
- **Response**: `200 OK` `AccessEntryDto`

---

### Tracks & Prizes (`/api/v1/tracks`, `/api/v1/admin/tracks`)

All responses include `Cache-Control: no-store`. Tracks support `MAIN` and `SPONSOR` categories; nested prizes carry `prizeName` and a free-form string `prize` (e.g. `"$5,000"`, `"$2,000 Cloud Credits"`) usable as winner tags on future project submissions.

#### `GET /api/v1/tracks`

- **Access**: Public
- **Query Params**: `page` (`>= 1`), `limit` (`1..=100`), `kind` (`MAIN` | `SPONSOR`), `sponsorId` (UUID), `q` (`<= 200` chars, no `\0`; matches track name/description, sponsor name, or prize name/reward)
- **Response (`200 OK`)**: Paginated `ListTracksResponse` ordered by `(displayOrder, createdAt, id)` with embedded `sponsor` summary (for `SPONSOR` tracks) and ordered `prizes[]`.

#### `GET /api/v1/tracks/{track_id}`

- **Access**: Public
- **Response**: `200 OK` `TrackDto` or `404`.

#### `POST /api/v1/admin/tracks`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "name": "Best on Cloud", "kind": "SPONSOR", "sponsorId": "<uuid>", "description": "...", "displayOrder": 1 }`
- **Response**: `201 Created` `TrackDto`, `400`, `401`, `403`, `404` (missing sponsor), `409` (duplicate name), or `422`.

#### `PATCH /api/v1/admin/tracks/{track_id}`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: Partial update (empty `{}` returns `422`); enforces effective `(kind, sponsorId)` invariant (`MAIN` <=> `sponsorId == null`). Changing `kind` or `sponsorId` returns `409` if any `SUBMITTED` project references the track (non-destructive edits like `name`/`description`/`displayOrder` still succeed).
- **Response**: `200 OK` `TrackDto`, `400`, `401`, `403`, `404`, `409`, or `422`.

#### `DELETE /api/v1/admin/tracks/{track_id}`

- **Access**: Root `ADMIN` only + CSRF (`4 KiB` body limit)
- **Behavior**: Deletes track (cascading `track_prizes`) and logs `TRACK_DELETED` with `deletedPrizeCount`. Returns `409` if any `SUBMITTED` project references the track as `mainTrackId` or in `project_sponsor_applications`.
- **Response**: `204 No Content` or `404`.

#### `POST /api/v1/admin/tracks/{track_id}/prizes`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "prizeName": "1st Place", "prize": "$5,000 + Trophy", "description": "...", "displayOrder": 1 }`
- **Response**: `201 Created` `TrackPrizeDto`, `404` (track not found), `409` (duplicate `prizeName` in track), or `422`.

#### `PATCH /api/v1/admin/tracks/{track_id}/prizes/{prize_id}`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: Partial update scoped to `(track_id, prize_id)` (empty `{}` returns `422`).
- **Response**: `200 OK` `TrackPrizeDto`, `404` (missing or wrong track), `409`, or `422`.

#### `DELETE /api/v1/admin/tracks/{track_id}/prizes/{prize_id}`

- **Access**: Root `ADMIN` only + CSRF (`4 KiB` body limit)
- **Response**: `204 No Content` or `404` (missing or wrong track).

---

### Projects (`/api/v1/projects`)

All responses include `Cache-Control: no-store`. `PARTICIPANT` only; writes require CSRF and an open event window (`startAt <= now < endAt`).

#### `POST /api/v1/projects`

- **Access**: `PARTICIPANT` (active team member) + CSRF (`256 KiB` limit)
- **Body**: `{ "name": "Nexus Protocol" }` (`name` optional, `1..=80` chars)
- **Response**: `201 Created` `ProjectDetailDto` (`status: "DRAFT"`, `revision: 0`, `completion` checklist), `403` (not on a team / window closed), or `409` (team already has a project).

#### `GET /api/v1/projects/me`

- **Access**: `PARTICIPANT` (works after `endAt`)
- **Response**: `200 OK` `ProjectDetailDto` or `404`.

#### `PATCH /api/v1/projects/me`

- **Access**: `PARTICIPANT` (active team member) + CSRF (`256 KiB` limit)
- **Body**: Partial multi-step update with required `expectedRevision`:
  - Step 1: `name` (`<= 80`), `tagline` (single-line `<= 140`), `description` / `howItsMade` (Markdown `<= 20000`)
  - Step 2: `mainTrackId` (`MAIN` track UUID), `sourceCodeUrl` / `liveDemoUrl` (`https://`), `pitchDeckUrl` (Google Drive / Slides `https://`)
  - Step 3: `logoUrl`, `coverImageUrl`, `galleryImages` (`0..=6`, R2 `https://`), `demoVideoUrl` (strict YouTube URL, normalized)
  - Step 4: `techStack` (6 buckets: `languages` `0..=10`, others `0..=15`), `chains` (`0..=10`), `deployments` (`0..=15`, `contractName`, `contractAddress`, `chain`, `network`: `MAINNET|TESTNET|LOCALNET`, optional `explorerUrl`)
  - Step 5: `sponsorApplications` (`0..=10` distinct `SPONSOR` tracks: `integrationExplanation`, `codeReferenceUrls` `0..=5`, `feedbackRating` `1..=10`, `feedbackComment`)
- **Behavior**: Locks `teams` -> `projects` `FOR UPDATE`, rejects stale `expectedRevision` (`409`), rejects `DISQUALIFIED` (`403`), bumps `revision`, and rolls back if an already-`SUBMITTED` project would become invalid (`422`).
- **Response**: `200 OK` `ProjectDetailDto`.

#### `POST /api/v1/projects/me/submit`

- **Access**: `PARTICIPANT` (active team member) + CSRF (`64 KiB` limit)
- **Body**: `{ "expectedRevision": 5 }`
- **Behavior**: Enforces team size (`minTeamSize..=maxTeamSize`), verifies all tracks still exist with matching kinds, enforces all required fields across Steps 1–5, and accepts both initial submissions and resubmissions while open. Each success advances the revision and records an audit entry. `submittedAt` retains the first submission time.
- **Response**: `200 OK` `ProjectDetailDto`, `403`, `404`, `409` (stale revision), or `422`.

---

### Sponsor Portal (`/api/v1/sponsor`)

All responses include `Cache-Control: no-store`. `SPONSOR` role only. Accessible immediately once any project is `SUBMITTED` (no waiting for `endAt` or `showcaseReleaseAt`).

#### `GET /api/v1/sponsor/projects`

- **Access**: `SPONSOR`
- **Query Params**: `page` (default `1`), `limit` (`1..=100`, default `25`), `appliedToUs` (`true|false`), `trackId` (must belong to caller's sponsor org -> `403` otherwise), `mainTrackId` (UUID), `chain` (`<= 60` chars, case-insensitive), `q` (`<= 200` chars)
- **Behavior**: Returns **all** `SUBMITTED` projects; `mySponsorApplications` is filtered in SQL strictly to tracks owned by the caller's sponsor organization (`[]` if the project did not apply to this sponsor). Omits member emails and competitor applications/feedback.
- **Response**: `200 OK` paginated `ListSponsorProjectsResponse`.

#### `GET /api/v1/sponsor/projects/{project_id}`

- **Access**: `SPONSOR`
- **Response**: `200 OK` `SponsorProjectDetailDto` (all submitted fields, public team members without emails, public winner awards, and caller-org-only `mySponsorApplications`), or `404` for missing/`DRAFT`/`DISQUALIFIED`.

---

### Admin & OC — Projects & Winner Awards (`/api/v1/admin/projects`)

All responses include `Cache-Control: no-store`.

#### `GET /api/v1/admin/projects`

- **Access**: `OC`, root `ADMIN`
- **Query Params**: `page`, `limit`, `status` (`DRAFT|SUBMITTED|DISQUALIFIED`), `mainTrackId`, `sponsorTrackId`, `chain` (`<= 60`), `hasAwards` (`true|false`), `q` (`<= 200`)
- **Response**: `200 OK` paginated `ListAdminProjectsResponse`.

#### `GET /api/v1/admin/projects/{project_id}`

- **Access**: `OC`, root `ADMIN`
- **Response**: `200 OK` `AdminProjectDetailDto` (team member emails, **all** sponsor applications & feedback, awards, completion checklist, audit columns), or `404`.

#### `POST /api/v1/admin/projects/{project_id}/awards`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "prizeId": "<uuid>" }`
- **Behavior**: Locks project and prize `FOR UPDATE`, requires `SUBMITTED` status (`409` otherwise), prevents duplicate `(projectId, prizeId)` (`409`), logs `PROJECT_AWARD_ASSIGNED`. Root `ADMIN` may assign any existing prize to a `SUBMITTED` project (including discretionary/special awards).
- **Response**: `201 Created` `ProjectAwardDto`, `403`, `404`, or `409`.

#### `DELETE /api/v1/admin/projects/{project_id}/awards/{prize_id}`

- **Access**: Root `ADMIN` only + CSRF (`4 KiB` body limit)
- **Response**: `204 No Content` (logs `PROJECT_AWARD_REMOVED`) or `404`.

#### `POST /api/v1/admin/projects/{project_id}/disqualify`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "reason": "Plagiarism" }` (`1..=500` chars, trimmed, no `\0`)
- **Behavior**: Marks `DISQUALIFIED` (hides from sponsor portal & showcase) and logs `PROJECT_DISQUALIFIED`. Existing `project_awards` rows are preserved during disqualification/appeal review so reinstatement restores them cleanly (and `hasAwards=true` still reflects them in admin views).
- **Response**: `200 OK` `AdminProjectDetailDto`, `404`, `409` (already disqualified), or `422`.

#### `POST /api/v1/admin/projects/{project_id}/reinstate`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "reason": "Appeal approved" }` (`1..=500` chars, trimmed, no `\0`)
- **Behavior**: Clears disqualification and restores `SUBMITTED` (if `submittedAt` is set) or `DRAFT`; logs `PROJECT_REINSTATED`.
- **Response**: `200 OK` `AdminProjectDetailDto`, `404`, `409` (not disqualified), or `422`.

---

### Public Showcase (`/api/v1/showcase`)

All responses include `Cache-Control: no-store`. Gated by `assert_showcase_open` (`now >= showcaseReleaseAt`; fails closed with `403` when unconfigured or before release).

#### `GET /api/v1/showcase/projects`

- **Access**: Public (after `showcaseReleaseAt`)
- **Query Params**: `page`, `limit`, `mainTrackId`, `sponsorTrackId` (matches projects **awarded a prize** in that sponsor track — never leaks non-winning private applications), `chain` (`<= 60`), `winnersOnly` (`true|false`), `q` (`<= 200`)
- **Response**: `200 OK` paginated `ListShowcaseProjectsResponse` (`SUBMITTED` projects only, with winner prize badges).

#### `GET /api/v1/showcase/projects/{slug}`

- **Access**: Public (after `showcaseReleaseAt`)
- **Behavior**: Case-insensitive slug lookup. Omits member emails, `joinCode`, private sponsor applications/feedback, disqualification reasons, and audit actor UUIDs.
- **Response**: `200 OK` `ShowcaseProjectDetailDto`, `403` (showcase not open), or `404` (missing/`DRAFT`/`DISQUALIFIED`).

---

### Public Sponsor Directory (`/api/v1/sponsors`)

All responses include `Cache-Control: no-store`.

#### `GET /api/v1/sponsors`

- **Access**: Public
- **Query Params**: `q` (`<= 200`, escaped `ILIKE`), `page` (default `1`), `limit` (`1..=100`, default `25`)
- **Response**: `200 OK` paginated `ListPublicSponsorsResponse` (`id`, `name`, `logoUrl`, `description`, `websiteUrl`; omits audit columns).

#### `GET /api/v1/sponsors/{sponsor_id}`

- **Access**: Public
- **Response**: `200 OK` `PublicSponsorDetailDto` (sponsor fields + its `SPONSOR` tracks & ordered prizes), `400`, or `404`.

---

### Sponsor Analytics & Export (`/api/v1/sponsor/stats`, `/api/v1/sponsor/projects/export`)

#### `GET /api/v1/sponsor/stats`

- **Access**: `SPONSOR` (`Cache-Control: no-store`)
- **Response**: `200 OK` `SponsorStatsResponse` (`totalSubmittedProjects`, `appliedToUsCount`, per-track `submittedApplicantCount`, `ratedCount`, and `averageFeedbackRating` over `SUBMITTED` projects only).

#### `GET /api/v1/sponsor/projects/export`

- **Access**: `SPONSOR` (`Cache-Control: no-store`)
- **Query Params**: `appliedToUs`, `trackId` (own tracks only -> `403` otherwise), `mainTrackId`, `chain`, `q`
- **Response**: `200 OK` `text/csv; charset=utf-8` (`Content-Disposition: attachment; filename="sponsor-projects.csv"`, `X-Export-Truncated: true|false`), read from a consistent `REPEATABLE READ` snapshot, bounded to `10,000` rows / `16 MiB`, formula-injection neutralized (`'` prefix on `=`, `+`, `-`, `@`, `|`, `\t`, `\r`, `\n`, `\x0B`, `\x0C`, and trimmed/zero-width-stripped formula starters). Multi-track columns prefix entries with `<trackName>:` (followed by a space) so optional fields never misalign. Contains all `SUBMITTED` projects with caller-org-only applications/feedback (no emails, no competitor data).

---

### Organizer Dashboard, Emergency Overrides & Exports (`/api/v1/admin/*`)

All responses include `Cache-Control: no-store`.

#### `GET /api/v1/admin/stats`

- **Access**: `OC`, root `ADMIN`
- **Response**: `200 OK` `AdminStatsResponse` (`allowlist`, `teams`, `projects` incl. `totalAwards` — which includes preserved awards on disqualified projects — and `byTrack`). For `OC`, `allowlist.oc` is omitted and `OC` rows are excluded from totals in SQL.

#### `POST /api/v1/admin/teams/{team_id}/transfer-leader`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit; bypasses event window)
- **Body**: `{ "newLeaderId": "<uuid>", "reason": "Leader unreachable" }` (`reason`: `1..=500` chars)
- **Response**: `200 OK` `AdminTeamDto` (logs `ADMIN_TEAM_LEADER_TRANSFERRED`), `404`, `409`, or `422`.

#### `DELETE /api/v1/admin/teams/{team_id}`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit; bypasses event window)
- **Body**: `{ "reason": "Duplicate team" }` (`1..=500` chars)
- **Behavior**: Cascades memberships, project, sponsor applications, and awards; logs `ADMIN_TEAM_DISBANDED`.
- **Response**: `204 No Content`, `404`, or `422`.

#### `POST /api/v1/admin/users/{user_id}/disable`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "reason": "Abuse report" }` (`1..=500` chars)
- **Behavior**: Sets `users.disabled_at`, immediately revokes all active sessions, blocks self/root `ADMIN` (`409`), logs `USER_DISABLED`.
- **Response**: `200 OK` `AdminUserStatusDto`, `404`, `409`, or `422`.

#### `POST /api/v1/admin/users/{user_id}/enable`

- **Access**: Root `ADMIN` only + CSRF (`64 KiB` body limit)
- **Body**: `{ "reason": "Resolved" }` (`1..=500` chars)
- **Behavior**: Clears `users.disabled_at` (previously revoked sessions remain dead), logs `USER_ENABLED`.
- **Response**: `200 OK` `AdminUserStatusDto`, `404`, `409`, or `422`.

#### `GET /api/v1/admin/exports/teams`

- **Access**: `OC`, root `ADMIN`
- **Query Params**: `q`, `minMembers`, `maxMembers`, `validSize`
- **Response**: `200 OK` `text/csv; charset=utf-8` (`teams.csv`, `X-Export-Truncated: true|false`), read from a `REPEATABLE READ` snapshot, bounded to `10,000` rows / `16 MiB`, formula-injection neutralized.

#### `GET /api/v1/admin/exports/projects`

- **Access**: `OC`, root `ADMIN`
- **Query Params**: `status`, `mainTrackId`, `sponsorTrackId`, `chain`, `hasAwards`, `q`
- **Response**: `200 OK` `text/csv; charset=utf-8` (`projects.csv`, `X-Export-Truncated: true|false`), read from a `REPEATABLE READ` snapshot, bounded to `10,000` rows / `16 MiB`, formula-injection neutralized.

---

## Rate Limiting & Load Shedding

Venue-Wi-Fi-safe, in-memory token-bucket rate limiting (`RATE_LIMIT_ENABLED=true` by default; no IP-based blocking):

- **Authenticated routes** are keyed strictly by `user_id` so shared venue Wi-Fi NAT users never affect one another.
- **Unauthenticated routes** use high global circuit-breakers to shed volumetric floods before exhausting PostgreSQL.
- **Health probes** (`/health`, `/api/v1/health`) are never rate-limited or load-shed.
- **Auth & CSRF run first**: invalid/forged requests return `401`/`403` before touching a user's token bucket.
- **In-flight load shedding**: `MAX_IN_FLIGHT_REQUESTS` (default `256`) returns `503 SERVICE_UNAVAILABLE` with `Retry-After: 1` when saturated.
- **Response headers** (CORS-exposed): `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`, `Retry-After` (on `429`/`503`), plus `Content-Disposition` and `X-Export-Truncated` on CSV exports.

| Tier | Key | Burst | Sustained | Applies To |
| :--- | :--- | :---: | :---: | :--- |
| `AuthRead` | `user_id` | `120` | `300/min` | Authenticated `GET` endpoints |
| `AuthWrite` | `user_id` | `40` | `120/min` | Authenticated `POST`/`PATCH`/`DELETE` endpoints |
| `TeamJoin` | `user_id` | `15` | `30/min` | `POST /api/v1/teams/join` |
| `MediaUpload` | `user_id` | `15` | `30/min` | `POST /api/v1/media/{images,videos}` |
| `CsvExport` | `user_id` | `10` | `20/min` | `/api/v1/admin/exports/*`, `/api/v1/sponsor/projects/export` |
| `OAuthStartGlobal` | `global` | `150` | `400/min` | `GET /api/v1/auth/google/start` |
| `OAuthCallbackGlobal` | `global` | `200` | `600/min` | `GET /api/v1/auth/google/callback` |
| `PublicGlobal` | `global` | `500` | `3,000/min` | Public read routes (`/event`, `/tracks*`, `/sponsors*`, `/showcase/*`, `/users/{id}`) |

---

## Offline CLI

```bash
cd backend

# Seed singleton root ADMIN (idempotent for same email)
cargo run --bin bootstrap_admin -- --email admin@example.com

# Audited rotation / session reset (revokes all active admin sessions)
cargo run --bin bootstrap_admin -- --email new-admin@example.com --rotate --reason "Handover"
```

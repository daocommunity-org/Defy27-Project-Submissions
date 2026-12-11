# 06 — Project Drafts and Validation

## 1. Draft Model & Optimistic Concurrency

- **One Draft per Team:** Created via `POST /events/{eventId}/projects` with optional initial fields; incomplete drafts are permitted for autosave (~750 ms debounce).
- **Strict Revision Locking (`ETag` / `If-Match`):**
  - Every draft read (`GET /projects/{projectId}`, `GET /projects/{projectId}/validation`) returns `ETag: "revision-<N>"` and `"revision": N` in the JSON body.
  - **Every** draft mutation (`PATCH`/`PUT` on information, media, technologies, deployments, video, future-development, sponsor applications, and `POST /submit`) **must** include `If-Match: "revision-<N>"`.
  - Missing `If-Match` returns `428 Precondition Required`.
  - Stale revision returns `409 Conflict` (`REVISION_CONFLICT`); clients must refetch and merge explicitly (no silent last-write-wins).
  - Every successful draft write locks `projects` (`FOR UPDATE`) and increments `revision` transactionally.
- **Unknown Fields:** All write DTOs use `deny_unknown_fields`; unknown properties (e.g. a participant sending `prizeIds`) are rejected with `400`/`422`.

---

## 2. Form Sections & Validation Rules

All required checks apply at **finalization (`POST /submit`)**, while type/length/format bounds are enforced on draft writes.

### 2.1 Project Information
| API Field | Type | Final Required | Validation Rules |
|---|---|---|---|
| `name` | `string` | Yes | 3–60 Unicode characters, trimmed |
| `trackId` | `UUID` | Yes | Must be one of the 3 active tracks for the event |
| `shortDescription` | `string` | Yes | 1–100 Unicode code points, single-line plain text (no `\r` or `\n`) |
| `description` | `string` (Markdown) | Yes | Nonblank, max 20,000 characters |
| `howItsMade` | `string` (Markdown) | Yes | Nonblank, max 20,000 characters |
| `sourceCodeUrl` | `string` (HTTPS URL) | Yes | Valid `https://` URL, max 2,048 characters |
| `liveDemoUrl` | `string` (HTTPS URL) \| `null` | No | Valid `https://` URL, max 2,048 characters |

- **Markdown Sanitization:** Supports headings, lists, links, tables, blockquotes, fenced code, inline code, emphasis, and task lists. Stored as original Markdown; rendered with sanitized allowlisted HTML (no `<script>`, raw HTML, `javascript:` URLs, `<iframe>`, or unsanitized SVG).
- **Public Slug:** Generated once from project name, unique per event, and **stable** after subsequent renames.

### 2.2 Media
- `logoAssetId` (UUID, required at final): 1 `READY` asset of kind `LOGO` belonging to this project (PNG/JPEG/WebP, ≤ 5 MiB, exact 1:1 square, ≥ 128×128).
- `coverAssetId` (UUID, required at final): 1 `READY` asset of kind `COVER` belonging to this project (PNG/JPEG/WebP, ≤ 10 MiB, 16:9 recommended, not enforced).
- `gallery` (array, required at final): 3–6 items, each `{ assetId, caption? }` with `READY` asset of kind `GALLERY` belonging to this project (PNG/JPEG/WebP, ≤ 10 MiB each, 16:9 recommended, not enforced).
- Logo and cover are **not** counted as gallery images and cannot be reused across kinds.

### 2.3 Technologies & Deployments
- `usesBlockchain` (`boolean | null`, required non-null at final): Explicit `false` is valid for non-blockchain tracks; `true` requires ≥ 1 entry in `deployments`. Unselected (`null`) is never treated as `false`.
- `deployments` (array): Each item `{ chainId?, chainName, networkName, environment, contractAddress?, explorerUrl? }`. `environment` ∈ `MAINNET | TESTNET | OTHER`. Supports catalog selection or custom chains.
- `mainTechnologies` (required at final): 1–10 tags (`{ technologyId?, label }`).
- `frameworks` (optional): 0–15 tags.
- `otherTechnologies` (optional): 0–20 tags.
- Tags are trimmed, max 60 chars, deduplicated case-insensitively per category, and stored as labels so catalog edits do not alter drafts/snapshots.

### 2.4 Demo Video
- `demoVideoUrl` (`string | null`, required non-null at final): Max 2,048 chars.
- Accepts HTTPS `youtube.com/watch?v=...`, `youtu.be/...`, and `youtube.com/shorts/...` URLs only.
- Parsed via URL library with exact host allowlist and 11-char video ID regex `[A-Za-z0-9_-]{11}`.
- Normalized to `https://www.youtube.com/watch?v=<id>`. Embed URL derived strictly from validated ID.
- Private videos, playlists alone, channel URLs, and arbitrary hosts are rejected.

### 2.5 Future Development
- `continuationIntent` (`YES | MAYBE | NO | null`, required non-null at final).
- `futurePlans` (`string | null`, optional): Max 2,000 chars; shown when `YES`/`MAYBE`, cleared if `NO`. Private to team, OC, and Admin.

### 2.6 Sponsor Applications (Optional)
- Configurable cap (`events.max_sponsors`; default: no cap beyond active sponsors).
- Each application targets one active `sponsorId` and requires at finalization:
  - `justification`: Markdown, nonblank, max 10,000 chars.
  - `sourceLinks`: 1–5 distinct HTTPS URLs.
  - `feedback`: Plain text, nonblank, max 5,000 chars.
  - `productRating`: Explicit integer `1`–`10` (no default selection).

---

## 3. Project Draft, Sponsor Application & Catalog Endpoints

Base prefix: `E` = `/api/v1/events/{eventId}`, `P` = `/api/v1/events/{eventId}/projects/{projectId}`.  
All unsafe requests require `Cookie`, `X-CSRF-Token`, `Origin`, and `If-Match: "revision-<N>"` (except `POST /events/{eventId}/projects`).

### 3.1 `POST /api/v1/events/{eventId}/projects`
Create the team's single project draft.
- **Access:** Active member of a team in `{eventId}` that does not yet have a project.
- **Request Body:** `{ "name": "Nexus" }` (name optional).
- **Response (`201 Created`):** Headers: `ETag: "revision-0"`. Returns full draft object.
- **Errors:** `403 FORBIDDEN` (not on a team), `409 CONFLICT` (team already has a project).

### 3.2 `GET /api/v1/events/{eventId}/projects/me`
- **Access:** `PARTICIPANT`
- **Response (`200 OK`):** Draft summary object or `null`.

### 3.3 `GET /api/v1/events/{eventId}/projects/{projectId}`
- **Access:** Own team member only.
- **Response (`200 OK`):** Headers: `ETag: "revision-42"`. Returns full draft (all 7 sections, `revision`, `latestSubmissionId`, `status`, section completion flags).

### 3.4 `PATCH /api/v1/events/{eventId}/projects/{projectId}/information`
Partial update of project info fields (absent = unchanged, explicit `null` clears `liveDemoUrl`).
- **Headers:** `If-Match: "revision-42"`
- **Request Body:**
  ```json
  {
    "name": "Nexus",
    "trackId": "aa0e8400-e29b-41d4-a716-446655440000",
    "shortDescription": "Coordination for autonomous applications.",
    "description": "## Overview\n...",
    "howItsMade": "## Architecture\n...",
    "sourceCodeUrl": "https://github.com/team-nexus/nexus",
    "liveDemoUrl": null
  }
  ```
- **Response (`200 OK`):** Headers: `ETag: "revision-43"`. Returns `{ "revision": 43, "information": { ... } }`.

### 3.5 `PUT /api/v1/events/{eventId}/projects/{projectId}/media`
Replace media attachments.
- **Headers:** `If-Match: "revision-43"`
- **Request Body:**
  ```json
  {
    "logoAssetId": "bb0e8400-...",
    "coverAssetId": "cc0e8400-...",
    "gallery": [
      { "assetId": "dd0e8400-...", "caption": "Dashboard view" },
      { "assetId": "ee0e8400-...", "caption": null },
      { "assetId": "ff0e8400-..." }
    ]
  }
  ```
- **Response (`200 OK`):** Headers: `ETag: "revision-44"`. Returns updated media section and `revision`.

### 3.6 `PUT /api/v1/events/{eventId}/projects/{projectId}/technologies`
- **Headers:** `If-Match: "revision-44"`
- **Request Body:**
  ```json
  {
    "mainTechnologies": [{ "technologyId": "110e8400-...", "label": "Rust" }],
    "frameworks": [{ "label": "Axum" }],
    "otherTechnologies": [{ "label": "PostgreSQL" }]
  }
  ```
- **Response (`200 OK`):** Headers: `ETag: "revision-45"`. Returns updated technologies section and `revision`.

### 3.7 `PUT /api/v1/events/{eventId}/projects/{projectId}/deployments`
- **Headers:** `If-Match: "revision-45"`
- **Request Body:**
  ```json
  {
    "usesBlockchain": true,
    "deployments": [
      {
        "chainId": "220e8400-...",
        "chainName": "Base",
        "networkName": "Base Sepolia",
        "environment": "TESTNET",
        "contractAddress": "0x1234...",
        "explorerUrl": "https://sepolia.basescan.org/address/0x1234..."
      }
    ]
  }
  ```
- **Response (`200 OK`):** Headers: `ETag: "revision-46"`. Returns updated deployments section and `revision`.

### 3.8 `PUT /api/v1/events/{eventId}/projects/{projectId}/video`
- **Headers:** `If-Match: "revision-46"`
- **Request Body:** `{ "demoVideoUrl": "https://youtu.be/dQw4w9WgXcQ" }` (or `null` to clear)
- **Response (`200 OK`):** Headers: `ETag: "revision-47"`. Returns canonicalized `{ "revision": 47, "demoVideoUrl": "https://www.youtube.com/watch?v=dQw4w9WgXcQ" }`.

### 3.9 `PATCH /api/v1/events/{eventId}/projects/{projectId}/future-development`
- **Headers:** `If-Match: "revision-47"`
- **Request Body:** `{ "continuationIntent": "YES", "futurePlans": "Launching mainnet beta in Q2." }`
- **Response (`200 OK`):** Headers: `ETag: "revision-48"`. Returns updated section and `revision`.

### 3.10 `GET /api/v1/events/{eventId}/projects/{projectId}/validation`
- **Access:** Own team member.
- **Response (`200 OK`):** Headers: `ETag: "revision-48"`.
  ```json
  {
    "valid": false,
    "revision": 48,
    "sections": {
      "information": true,
      "media": false,
      "technologies": true,
      "deployments": true,
      "video": true,
      "futureDevelopment": true,
      "sponsorApplications": true
    },
    "fields": [
      { "path": "media.gallery", "code": "MIN_ITEMS", "message": "Upload at least three gallery images" }
    ]
  }
  ```

### 3.11 `GET /api/v1/events/{eventId}/projects/{projectId}/preview`
- **Access:** Own team member.
- **Response (`200 OK`):** Returns both the private full review (team roster, sanitized rendered HTML, media delivery URLs, sponsor applications, YouTube embed ID) and a preview of the public showcase projection.

### 3.12 Participant Sponsor Application Endpoints
- `GET P/sponsor-applications` (`200 OK`): Lists all draft sponsor applications for the project.
- `POST P/sponsor-applications` (`201 Created`, requires `If-Match`): Body `{ "sponsorId": "uuid" }`. Creates empty draft application.
- `GET P/sponsor-applications/{applicationId}` (`200 OK`): Returns single draft application.
- `PUT P/sponsor-applications/{applicationId}` (`200 OK`, requires `If-Match`): Body `{ "justification": "...", "sourceLinks": ["https://..."], "feedback": "...", "productRating": 9 }`.
- `DELETE P/sponsor-applications/{applicationId}` (`204 No Content`, requires `If-Match`): Deletes draft application only (never affects immutable `submitted_applications`).

### 3.13 Event Catalog Endpoints (Read-Only for Event Access)
- `GET /api/v1/events/current` (`200 OK`): Active event settings, deadlines, and derived phase.
- `GET E/tracks` (`200 OK`): The three active tracks.
- `GET E/sponsors` (`200 OK`): Active sponsors and prize metadata.
- `GET E/sponsors/{id}/prizes` (`200 OK`): Active prizes for sponsor `{id}`.
- `GET E/catalog/chains?q=&environment=&page=1&limit=25` (`200 OK`): Paginated active chains.
- `GET E/catalog/technologies?q=&kind=&page=1&limit=25` (`200 OK`): Paginated active technology tags.

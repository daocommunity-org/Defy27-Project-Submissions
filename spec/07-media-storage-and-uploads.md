# 07 — Media Storage and Uploads

## 1. Architecture & Security Policy

- **Private Cloudflare R2 Bucket:** Images only (no video assets in MVP). R2 credentials are strictly server-side; the browser receives short-lived presigned `PUT` or multipart upload URLs.
- **Server-Generated Object Keys:** Never use client filenames in object paths.
  - Staging key: `events/{eventId}/projects/{projectId}/{kind}/{assetId}/original`
  - Immutable normalized key: `events/{eventId}/projects/{projectId}/{kind}/{assetId}/processed.webp`
  - Original filename is stored as display metadata only (`media_assets.original_filename`).
- **CORS Policy:** Configured on R2 to exact trusted frontend origins only, allowing required upload headers (`Content-Type`, `Content-Length`), exposing `ETag`, and disallowing broad wildcard credentials.
- **Lifecycle States (`media_status`):** `PENDING` → `UPLOADING` → `UPLOADED` → `PROCESSING` → `READY` | `FAILED` | `ABORTED`.

---

## 2. Upload & Worker Processing Flow

1. **Init (`POST /uploads`):**
   - Authorizes active team member, checks `kind` (`LOGO` | `COVER` | `GALLERY`), declared MIME (`image/png`, `image/jpeg`, `image/webp`), declared size (`LOGO` ≤ 5 MiB; `COVER`/`GALLERY` ≤ 10 MiB), project storage quota, and submission deadline.
   - Creates `media_assets` (`PENDING`) and `uploads` (`OPEN`) rows.
   - Returns `assetId`, `uploadId`, `strategy` (`SINGLE_PUT` or `MULTIPART`), `expiresAt`, and presigned URL(s) or `partSize`.
2. **Multipart (if `MULTIPART`):**
   - Client requests presigned URLs for numbered parts (`POST /uploads/{uploadId}/parts`), uploads directly to R2, and records returned `ETag`s.
   - Client may resume interrupted uploads via `GET /uploads/{uploadId}`.
3. **Complete (`POST /uploads/{uploadId}/complete`):**
   - Authorizes current team member and valid `OPEN` session (locks `uploads` row).
   - For multipart, completes R2 multipart upload using verified part numbers and ETags.
   - Performs R2 `HEAD` object to verify actual byte size against limits.
   - Atomically sets `uploads.state = COMPLETE`, `media_assets.status = PROCESSING`, and enqueues a `jobs` record (`validate_image`).
   - Returns `202 Accepted` (idempotent on repeat calls). Clients **cannot** mark an asset `READY`.
4. **Sandboxed Worker Validation:**
   - Reads staging object from R2, verifies magic bytes (rejects non-images, SVGs, HTML, polyglots), decodes image inside resource-capped sandbox (CPU/memory/time limits, no shell interpolation).
   - Strips EXIF/metadata, normalizes to WebP (`processed_key`), computes SHA-256 checksum.
   - **LOGO:** Enforces exact `1:1` aspect ratio (`width === height`) and `>= 128×128` px.
   - **COVER / GALLERY:** Retains proportions (16:9 recommended in UI, not enforced).
   - Marks `media_assets.status = READY` (or `FAILED` with safe `error_code`).
5. **Attachment & Retention:**
   - Only `READY` assets belonging to the same project and matching `kind` can be attached via `PUT /projects/{projectId}/media`.
   - Replacing an image creates a new `assetId`; assets referenced by any `submission_assets` row are **never** deleted by orphan cleanup.
   - Cleanup locks `media_assets` state to avoid racing with attachment.
6. **Delivery:**
   - Private drafts/submissions use short-lived authorized signed GET URLs or an authorization-aware proxy.
   - Public delivery is allowed only for assets referenced by an active `publications` record.

---

## 3. Upload & Asset Endpoints

Base prefix: `P` = `/api/v1/events/{eventId}/projects/{projectId}`.  
All endpoints require `Cookie: __Host-hackathon_session=...` and active team membership. Unsafe methods require `X-CSRF-Token` and `Origin`. Upload operations do **not** require `If-Match` and do **not** increment project `revision` until `PUT P/media` attaches the asset.

### 3.1 `POST /api/v1/events/{eventId}/projects/{projectId}/uploads`
- **Request Body:**
  ```json
  {
    "kind": "LOGO",
    "filename": "team-logo.png",
    "mimeType": "image/png",
    "sizeBytes": 524288
  }
  ```
- **Response (`201 Created`):**
  ```json
  {
    "assetId": "bb0e8400-e29b-41d4-a716-446655440010",
    "uploadId": "cc0e8400-e29b-41d4-a716-446655440011",
    "strategy": "SINGLE_PUT",
    "uploadUrl": "https://r2.example.com/...",
    "requiredHeaders": { "Content-Type": "image/png" },
    "partSize": null,
    "expiresAt": "2026-12-10T12:15:00Z"
  }
  ```
- **Errors:** `403 FORBIDDEN` (removed from team or past deadline), `413 PAYLOAD_TOO_LARGE`, `422 VALIDATION_FAILED` (unsupported MIME), `429 RATE_LIMITED`.

### 3.2 `POST /api/v1/events/{eventId}/projects/{projectId}/uploads/{uploadId}/parts`
- **Request Body:** `{ "partNumbers": [1, 2, 3] }`
- **Response (`200 OK`):** `{ "parts": [{ "partNumber": 1, "uploadUrl": "https://...", "expiresAt": "..." }] }`

### 3.3 `GET /api/v1/events/{eventId}/projects/{projectId}/uploads/{uploadId}`
- **Response (`200 OK`):** `{ "uploadId": "...", "assetId": "...", "state": "OPEN", "uploadedParts": [{ "partNumber": 1, "etag": "\"abc\"" }], "expiresAt": "..." }`

### 3.4 `POST /api/v1/events/{eventId}/projects/{projectId}/uploads/{uploadId}/complete`
- **Request Body:** `{ "parts": [{ "partNumber": 1, "etag": "\"abc\"" }] }` (empty/omitted for `SINGLE_PUT`).
- **Response (`202 Accepted`):** `{ "assetId": "...", "status": "PROCESSING" }`

### 3.5 `POST /api/v1/events/{eventId}/projects/{projectId}/uploads/{uploadId}/abort`
- **Response (`204 No Content`):** Aborts R2 multipart upload and marks `ABORTED`.

### 3.6 `GET /api/v1/events/{eventId}/projects/{projectId}/assets`
- **Query Params:** `page` (default 1), `limit` (default 25, max 100).
- **Response (`200 OK`):** Paginated list of project `media_assets` metadata.

### 3.7 `GET /api/v1/events/{eventId}/projects/{projectId}/assets/{assetId}`
- **Response (`200 OK`):** `{ "id": "...", "kind": "LOGO", "status": "READY", "verifiedMime": "image/webp", "actualBytes": 142000, "width": 512, "height": 512, "errorCode": null, "readyAt": "..." }`

### 3.8 `GET /api/v1/events/{eventId}/projects/{projectId}/assets/{assetId}/delivery`
- **Response (`200 OK`):** `{ "url": "https://...", "expiresAt": "..." }` (Headers: `Cache-Control: no-store`).

### 3.9 `DELETE /api/v1/events/{eventId}/projects/{projectId}/assets/{assetId}`
- **Response (`204 No Content`):** Soft-deletes asset if unattached and unreferenced by any `submission_assets`.
- **Errors:** `409 CONFLICT` (`ASSET_IN_USE` if attached to draft or referenced by any immutable submission).

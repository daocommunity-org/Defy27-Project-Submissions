# 12 — API Conventions, Headers, Cookies and Errors

## 1. General REST Conventions

- **Base Path:** `/api/v1`
- **Route Abbreviations:**
  - `E` = `/events/{eventId}`
  - `P` = `/events/{eventId}/projects/{projectId}`
  - `T` = `/events/{eventId}/teams/{teamId}`
  - `A` = `/events/{eventId}/admin`
  - `S` = `/events/{eventId}/sponsor/{sponsorId}`
- **Identifiers:** UUID v4 strings on private routes; URL-safe slugs on public `/showcase` routes.
- **Serialization:** JSON `camelCase`; timestamps ISO-8601 UTC (`YYYY-MM-DDTHH:MM:SSZ`); unknown fields rejected (`deny_unknown_fields`) on all write payloads.
- **Success Status Codes:** `200 OK` (GET/PATCH/PUT), `201 Created` (POST create/submit), `202 Accepted` (async upload complete, bulk publish, async export), `204 No Content` (DELETE/logout/leave), `302 Found` / `303 See Other` (OAuth redirects).

---

## 2. Headers & Cookies Reference

### 2.1 Request Headers

| Header | Required On | Purpose |
|---|---|---|
| `Cookie` | All authenticated routes & OAuth callback | Carries `__Host-hackathon_session` (or `__Host-oauth_bind` on callback) |
| `X-CSRF-Token` | All unsafe (`POST`/`PUT`/`PATCH`/`DELETE`) cookie-authenticated routes | Session-bound CSRF token obtained from `GET /auth/csrf` |
| `Origin` | All unsafe cookie-authenticated routes | Verified against trusted frontend origin(s) (`Referer` fallback if absent) |
| `If-Match` | All project draft mutations & `POST P/submit` | Optimistic concurrency token (`"revision-<N>"`); `428` if missing, `409` if stale |
| `Idempotency-Key` | `POST P/submit` | Client-generated key scoping retry deduplication (`(user_id, scope, key)`) |
| `Content-Type` | `POST`/`PUT`/`PATCH` with body | `application/json` (or `text/csv` / `multipart/form-data` for bulk import) |

### 2.2 Response Headers

| Header | Sent On | Purpose |
|---|---|---|
| `Set-Cookie` | OAuth start/callback, logout | Sets/clears `__Host-hackathon_session` or `__Host-oauth_bind` (`HttpOnly; Secure; SameSite=Lax; Path=/`) |
| `ETag` | Project draft `GET` / mutation responses | Current draft revision (`"revision-<N>"`) |
| `Cache-Control` | Auth/private (`no-store`), Public showcase (`public, max-age=...`) | Prevents caching of sensitive tokens/URLs; enables bounded public caching |
| `X-Request-Id` | Every response | Unique correlation ID matching structured logs and error payloads |

### 2.3 Cookie Attributes Summary

| Cookie | `HttpOnly` | `Secure` | `SameSite` | `Path` | `Domain` | Lifetime |
|---|---|---|---|---|---|---|
| `__Host-hackathon_session` | `true` | `true` | `Lax` | `/` | *Omitted* | 24h absolute |
| `__Host-oauth_bind` | `true` | `true` | `Lax` | `/` | *Omitted* | 5–10 min (cleared on callback) |

---

## 3. Standard Error Envelope & Status Codes

All `4xx`/`5xx` API responses return a uniform JSON envelope (never stack traces or raw DB errors):

```json
{
  "error": {
    "code": "VALIDATION_FAILED",
    "message": "Submission is incomplete",
    "fields": [
      {
        "path": "media.gallery",
        "code": "MIN_ITEMS",
        "message": "Upload at least three gallery images"
      }
    ],
    "requestId": "9f8c2a1b-4d3e-4f5a-8b6c-1d2e3f4a5b6c"
  }
}
```

### HTTP Status Code Catalog

| Status | Error Code(s) | Meaning |
|---|---|---|
| `400 Bad Request` | `BAD_REQUEST`, `INVALID_CURSOR` | Malformed JSON, unknown fields, invalid query params/cursor, missing `Idempotency-Key` |
| `401 Unauthorized` | `UNAUTHENTICATED` | Missing, expired, or revoked `__Host-hackathon_session` |
| `403 Forbidden` | `FORBIDDEN`, `CSRF_INVALID`, `DEADLINE_PASSED` | Valid session lacking role/scope, CSRF/Origin failure, or closed phase window |
| `404 Not Found` | `NOT_FOUND` | Missing resource or concealed cross-tenant/unpublished resource |
| `409 Conflict` | `REVISION_CONFLICT`, `CONFLICT`, `IDEMPOTENCY_CONFLICT`, `ASSET_IN_USE` | Stale `If-Match`, duplicate membership/email, bound email edit, or idempotency payload mismatch |
| `413 Payload Too Large` | `PAYLOAD_TOO_LARGE` | File size or bulk import (>1,000 rows) exceeds limit |
| `422 Unprocessable Entity` | `VALIDATION_FAILED` | Semantic or schema validation failure (includes `fields[]`) |
| `428 Precondition Required` | `PRECONDITION_REQUIRED` | Missing `If-Match` header on a draft write |
| `429 Too Many Requests` | `RATE_LIMITED` | Rate limit exceeded (login, join code, uploads) |
| `503 Service Unavailable` | `SERVICE_UNAVAILABLE` | Transient database/storage unavailability |

---

## 4. Pagination Standards

### Private Dashboards (`access`, `teams`, `projects`, `submissions`, `sponsor/*`, `assets`)
- **Defaults:** `page = 1`, `limit = 25`, max `limit = 100`.
- **Envelope:** `{ "items": [...], "pagination": { "page", "limit", "totalItems", "totalPages", "hasNext", "hasPrevious" } }`.
- **Stability:** Always include a unique tie-breaker column (`id`) in `ORDER BY`. Filter by event and authorized scope **before** counting.
- **Keyset Cursor Mode:** Preferred for `audit-logs` and large exports.

# 03 — Allowlist and Access Management

## 1. Mandatory Allowlisting & Initial Setup

Every authenticated user must have an active persisted allowlist entry **before** their first Google OAuth sign-in:
- **Admin:** Singleton `admin_login_allowlist` row seeded via offline CLI `bootstrap-admin --email <approved-email>`.
  - Repeated execution with the same email is idempotent; a different email is rejected.
  - Rotation/recovery is offline-only, audited, and revokes all existing admin sessions.
- **Event Roles (`PARTICIPANT`, `SPONSOR`, `OC`):** Stored in `event_access` scoped to `event_id`.
  - Email normalization: `trim().toLowerCase()` — **no** dot or `+alias` rewriting.
  - No invitation email is required to authorize login; the entry itself is the gate.
  - Allowlist entries are **never hard-deleted** (`revoked_at` is used).

### Immediate Enforcement
- Revoking an `event_access` row, changing a role, or removing a sponsor's last `sponsor_staff` assignment revokes affected `sessions` in the **same database transaction**.
- Restoring a revoked entry clears `revoked_at`, but previously revoked sessions remain permanently invalid — the user must complete a fresh OAuth sign-in.

---

## 2. Access Management Endpoints

Base prefix: `A` = `/api/v1/events/{eventId}/admin`.

### 2.1 `GET /api/v1/events/{eventId}/admin/access`
- **Access:** `OC` (sees `PARTICIPANT` and `SPONSOR` rows) or `ADMIN` (sees all event roles).
- **Headers:** `Cookie: __Host-hackathon_session=...`
- **Query Parameters:**
  - `q` (string, optional): Case-insensitive email substring filter.
  - `role` (`PARTICIPANT` | `SPONSOR` | `OC`, optional): `OC` may filter `PARTICIPANT` or `SPONSOR` (returns `403` if `OC` requests `OC`); `ADMIN` may filter any event role.
  - `status` (`ACTIVE` | `REVOKED`, optional)
  - `registered` (`true` | `false`, optional): `true` if `user_id IS NOT NULL`, `false` if unbound.
  - `page` (integer ≥ 1, default `1`), `limit` (integer 1–100, default `25`).
- **Response (`200 OK`):**
  ```json
  {
    "items": [
      {
        "id": "880e8400-e29b-41d4-a716-446655440000",
        "eventId": "660e8400-e29b-41d4-a716-446655440001",
        "email": "bob@example.com",
        "role": "PARTICIPANT",
        "userId": null,
        "appointedBy": "550e8400-e29b-41d4-a716-446655440000",
        "createdAt": "2026-12-10T10:00:00Z",
        "revokedAt": null
      }
    ],
    "pagination": {
      "page": 1,
      "limit": 25,
      "totalItems": 120,
      "totalPages": 5,
      "hasNext": true,
      "hasPrevious": false
    }
  }
  ```

### 2.2 `POST /api/v1/events/{eventId}/admin/access`
Create a single allowlist entry.
- **Access:** `OC` (`PARTICIPANT` or `SPONSOR`) or `ADMIN` (`PARTICIPANT`, `SPONSOR`, `OC`).
- **Headers:** `Cookie`, `X-CSRF-Token`, `Origin`, `Content-Type: application/json`
- **Request Body:**
  ```json
  {
    "email": "carol@example.com",
    "role": "PARTICIPANT"
  }
  ```
- **Response (`201 Created`):** Returns the created `event_access` object. Writes `audit_logs`.
- **Errors:** `403 FORBIDDEN` (OC attempting `OC` role), `409 CONFLICT` (email already exists in event, active or revoked), `422 VALIDATION_FAILED` (invalid email format or `ADMIN` role).

### 2.3 `POST /api/v1/events/{eventId}/admin/access/import`
Bulk import participant emails.
- **Access:** `OC` or `ADMIN`. Always `PARTICIPANT` role only.
- **Headers:** `Cookie`, `X-CSRF-Token`, `Origin`, `Content-Type: application/json` (or `text/csv` / `multipart/form-data` with `email` header).
- **Limits:** Maximum **1,000 rows** per request (`413` or `422` if exceeded).
- **Request Body (JSON):**
  ```json
  {
    "emails": ["dave@example.com", "invalid-email", "carol@example.com"],
    "dryRun": false
  }
  ```
- **Behavior:**
  - Normalizes and deduplicates case-insensitively.
  - Never silently restores revoked users or changes privileged roles.
  - If `dryRun: true`, performs no DB mutations.
  - If `dryRun: false`, commits all valid new rows in one bounded transaction and writes an `audit_logs` summary (actor + counts).
- **Response (`200 OK`):**
  ```json
  {
    "dryRun": false,
    "counts": {
      "created": 1,
      "alreadyActive": 1,
      "duplicateInput": 0,
      "invalidEmail": 1,
      "revokedExists": 0,
      "roleConflict": 0
    },
    "results": [
      { "email": "dave@example.com", "outcome": "CREATED" },
      { "email": "invalid-email", "outcome": "INVALID_EMAIL" },
      { "email": "carol@example.com", "outcome": "ALREADY_ACTIVE" }
    ]
  }
  ```
  Possible `outcome` values: `CREATED`, `ALREADY_ACTIVE`, `DUPLICATE_INPUT`, `INVALID_EMAIL`, `REVOKED_EXISTS`, `ROLE_CONFLICT`.

### 2.4 `PATCH /api/v1/events/{eventId}/admin/access/{accessId}/email`
Correct an **unbound** (`user_id IS NULL`) allowlist email address.
- **Access:** `OC` (active `PARTICIPANT` or `SPONSOR` entries) or `ADMIN` (any active unbound event entry, subject to sponsor assignment consistency).
- **Headers:** `Cookie`, `X-CSRF-Token`, `Origin`, `Content-Type: application/json`
- **Request Body:**
  ```json
  {
    "email": "carol.corrected@example.com",
    "reason": "Typo in participant registration CSV"
  }
  ```
- **Concurrency & Rules:**
  - Locks `event_access` row (`FOR UPDATE`).
  - Rejects with `409 CONFLICT` if `user_id IS NOT NULL` (already registered — must revoke old entry and add new entry instead), if entry is revoked, or if the new email collides with any existing entry (active or revoked) in the event.
  - Never transfers an existing OAuth identity, team, or submission to a different email.
  - Audits old email, new email, reason, and actor in the same transaction.
- **Response (`200 OK`):** Returns updated `event_access` object.
- **Errors:** `403 FORBIDDEN`, `404 NOT_FOUND`, `409 CONFLICT`, `422 VALIDATION_FAILED`.

### 2.5 `PATCH /api/v1/events/{eventId}/admin/access/{accessId}`
Change an event allowlist entry's role.
- **Access:** `ADMIN` only.
- **Headers:** `Cookie`, `X-CSRF-Token`, `Origin`, `Content-Type: application/json`
- **Request Body:**
  ```json
  {
    "role": "OC",
    "reason": "Promoted to organizing committee"
  }
  ```
- **Rules:**
  - Rejects `ADMIN` target role (`422`).
  - Rejects if user has incompatible active `team_members` row until resolved (`409`).
  - Clears incompatible `sponsor_staff` assignments if moving away from `SPONSOR`.
  - Revokes all active sessions for `accessId` in the same transaction and logs to `audit_logs`.
- **Response (`200 OK`):** Returns updated `event_access` object.

### 2.6 `POST /api/v1/events/{eventId}/admin/access/{accessId}/revoke`
- **Access:** `OC` (`PARTICIPANT` or `SPONSOR`) or `ADMIN` (any event entry).
- **Headers:** `Cookie`, `X-CSRF-Token`, `Origin`, `Content-Type: application/json`
- **Request Body:** `{ "reason": "Withdrew from event" }`
- **Behavior:** Sets `revoked_at = now()`, revokes all active sessions bound to `accessId` in the same transaction, and writes `audit_logs`.
- **Response (`200 OK`):** Returns updated `event_access` object.

### 2.7 `POST /api/v1/events/{eventId}/admin/access/{accessId}/restore`
- **Access:** `OC` (`PARTICIPANT` or `SPONSOR`) or `ADMIN` (any event entry).
- **Headers:** `Cookie`, `X-CSRF-Token`, `Origin`, `Content-Type: application/json`
- **Request Body:** `{ "reason": "Re-admitted by organizer" }`
- **Behavior:** Clears `revoked_at = NULL` and writes `audit_logs`. Old revoked sessions remain invalid; user must sign in again via Google OAuth.
- **Response (`200 OK`):** Returns updated `event_access` object.

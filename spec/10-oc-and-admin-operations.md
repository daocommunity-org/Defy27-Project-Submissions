# 10 — OC and Administrator Operations

## 1. Global Event Management (`ADMIN` Only)

All unsafe requests require `Cookie: __Host-hackathon_session=...`, `X-CSRF-Token`, and `Origin`.

| Method | Route | Request / Response |
|---|---|---|
| `POST` | `/api/v1/admin/events` | Body: `{ slug, name, timezone, rulesVersion, rulesMarkdown, teamOpen, teamDeadline, submissionOpen, submissionDeadline, reviewReleaseAt?, showcaseReleaseAt?, minTeamSize, maxTeamSize, maxSponsors? }` → `201 Created` event object. |
| `GET` | `/api/v1/admin/events` | Query: `page`, `limit` → `200 OK` paginated events list. |
| `GET` | `/api/v1/admin/events/{id}` | `200 OK` full event details. |
| `POST` | `/api/v1/admin/events/{id}/activate` | Validates 3 active track slots (1–3) and valid settings, then sets `active = true` → `200 OK`. |

---

## 2. Event-Scoped OC & Admin Endpoints

Base prefix: `A` = `/api/v1/events/{eventId}/admin`.  
Access management endpoints (`A/access*`) are documented in [03-allowlist-and-access-management.md](./03-allowlist-and-access-management.md).

### 2.1 Operational Visibility (OC & Admin)
- `GET A/overview` (`OC`/`ADMIN`): `200 OK` counts of invited, registered, teams, drafts, submitted, and breakdowns by track and sponsor.
- `GET A/participants` (`OC`/`ADMIN`): Query `q`, `registrationStatus`, `teamStatus`, `accessStatus`, `page`, `limit` → `200 OK` paginated participants.
- `GET A/teams` (`OC`/`ADMIN`): Query `q`, `size`, `submissionStatus`, `page`, `limit` → `200 OK` paginated teams (never includes plaintext invite code).
- `GET A/teams/{teamId}` (`OC`/`ADMIN`): `200 OK` team details and roster (no plaintext invite code).
- `GET A/projects` (`OC`/`ADMIN`): Query `q`, `trackId`, `sponsorId`, `status`, `hasSubmission`, `page`, `limit` → `200 OK` paginated projects.
- `GET A/projects/{projectId}` (`OC`/`ADMIN`): `200 OK` working draft and submission summary.
- `GET A/submissions` (`OC`/`ADMIN`): Query `q`, `trackId`, `sponsorId`, `eligibility`, `page`, `limit` → `200 OK` latest submissions by default.
- `GET A/submissions/{submissionId}` (`OC`/`ADMIN`): `200 OK` full immutable submission version.
- `GET A/submissions/{submissionId}/assets/{assetId}` (`OC`/`ADMIN`): `200 OK` short-lived authorized asset delivery URL.
- `GET A/projects/{projectId}/submissions` (`OC`/`ADMIN`): `200 OK` paginated version history.

### 2.2 Overrides & Moderation (`ADMIN` Only)
All require `{ "reason": "..." }` in body and write `audit_logs`:
- `POST A/teams/{teamId}/override`: Body `{ "operation": "REMOVE_MEMBER" | "TRANSFER_LEADERSHIP" | "ARCHIVE", "targetUserId"?: "uuid", "reason": "..." }` → `200 OK`.
- `POST A/projects/{projectId}/disqualify`: Body `{ "reason": "..." }` → `200 OK` (unpublishes if published).
- `POST A/projects/{projectId}/reinstate`: Body `{ "reason": "..." }` → `200 OK`.

### 2.3 Event Settings, Tracks, Sponsors & Catalogs
- `GET A/settings` (`OC`/`ADMIN`): `200 OK` current event settings.
- `PATCH A/settings` (`ADMIN`): Body `{ ...settingsFields, "reason": "..." }` → `200 OK` (audited).
- `PUT A/tracks/{slot}` (`ADMIN`, `slot` ∈ `1..3`): Body `{ "slug", "name", "description", "iconUrl"?, "problemMarkdown"?, "judgingMarkdown"?, "active" }` → `200 OK`.
- `POST A/sponsors` (`ADMIN`): Create sponsor metadata → `201 Created`.
- `PATCH A/sponsors/{sponsorId}` (`ADMIN`): Update or deactivate sponsor → `200 OK`.
- `POST A/sponsors/{sponsorId}/prizes` (`ADMIN`): Create sponsor prize → `201 Created`.
- `PATCH A/sponsors/{sponsorId}/prizes/{prizeId}` (`ADMIN`): Update or deactivate prize → `200 OK`.
- `GET A/sponsors/{sponsorId}/staff` (`OC`/`ADMIN`): `200 OK` assigned users and invited emails.
- `PUT A/sponsors/{sponsorId}/staff/{accessId}` (`OC`/`ADMIN`): Assign sponsor account (works pre-login via `accessId`) → `200 OK`.
- `DELETE A/sponsors/{sponsorId}/staff/{accessId}` (`OC`/`ADMIN`): Revoke assignment (revokes sessions if last active assignment) → `204 No Content`.
- `GET A/sponsors/{sponsorId}/applications` (`OC`/`ADMIN`): `200 OK` paginated submitted applications.
- `PUT A/sponsors/{sponsorId}/applications/{applicationId}/categories` (`ADMIN`): Body `{ "prizeIds": [...], "reason": "..." }` → `200 OK` (audited override).
- `GET A/sponsors/{sponsorId}/analytics` (`OC`/`ADMIN`): `200 OK` counts and feedback/rating statistics.
- `POST A/catalog/chains` / `PATCH A/catalog/chains/{id}` (`ADMIN`): Create or update/deactivate chain.
- `POST A/catalog/technologies` / `PATCH A/catalog/technologies/{id}` (`ADMIN`): Create or update/deactivate technology tag.

### 2.4 Publications & Awards (`ADMIN` Write, `OC` Read)
- `PUT A/projects/{projectId}/publication` (`ADMIN`): Body `{ "submissionId": "uuid", "reason": "..." }` → `200 OK` (respects `publication_consent` and eligibility; builds sanitized `publications` projection & `search_document`).
- `DELETE A/projects/{projectId}/publication` (`ADMIN`): Body `{ "reason": "..." }` → `204 No Content` (sets `unpublished_at`).
- `POST A/publications/bulk` (`ADMIN`): Body `{ "action": "PUBLISH" | "UNPUBLISH", "projectIds": [...], "reason": "..." }` → `202 Accepted` async job.
- `GET A/awards` (`OC`/`ADMIN`): `200 OK` paginated awards (clearly separated into **Track Awards** via `trackId` and **Sponsor Awards** via `prizeId`, each with `title`, `rank`, and prize amount metadata from track/sponsor prize).
- `POST A/awards` (`ADMIN`): Body `{ "projectId", "submissionId", "trackId"?, "prizeId"?, "title", "rank"? }` (exactly one of `trackId` for Track Winner or `prizeId` for Sponsor Winner) → `201 Created`.
- `PATCH A/awards/{awardId}` (`ADMIN`): Body `{ "title"?, "rank"?, "published"?, "reason": "..." }` → `200 OK`.
- `DELETE A/awards/{awardId}` (`ADMIN`): Body `{ "reason": "..." }` → `204 No Content`.

### 2.5 Audit Logs & Async Exports
- `GET A/audit-logs` (`ADMIN` only): Query `actorId`, `action`, `from`, `to`, `cursor` (keyset preferred) → `200 OK`.
- `POST A/exports` (`OC`/`ADMIN`): Body `{ "dataset": "PARTICIPANTS" | "TEAMS" | "SUBMISSIONS" | "SPONSOR_APPLICATIONS", "filters": {}, "format": "CSV" | "JSON" }` → `202 Accepted` `{ "jobId": "uuid", "status": "PENDING" }`.
- `GET A/exports/{jobId}` (`Requesting OC/Admin`): `200 OK` `{ "jobId": "...", "status": "DONE", "downloadUrl": "https://...", "expiresAt": "..." }`. CSV exports escape formula-injection characters (`=`, `+`, `-`, `@`, `\t`, `\r`).

# 09 — Sponsor Portal and Judging

## 1. Access Gating & Isolation

- **Role & Assignment:** Requires active `event_access` (`role = SPONSOR`) **and** an active `sponsor_staff` row for `{sponsorId}`. Cross-sponsor access returns `403` or `404`.
- **Immediate Access to Submitted Projects:** Sponsors can access the Sponsor Portal (`S/overview`, `S/applications`, `S/feedback`, `S/analytics`, `S/exports`) as soon as any team has submitted a project (no deadline gate). Teams can still edit and resubmit their project until `events.end_at`, and sponsors always see the latest submitted version.
- **Frozen Latest Eligible Only:** Sponsors see **only** the latest eligible (`disqualified_at IS NULL`) `submissions` version — never working drafts or superseded versions.
- **Full-Event Project Browsing + Isolated Applications:**
  - In the Sponsor Portal, sponsors have a dedicated view to browse **all** eligible submitted projects in the event with full submission details (`name`, `shortDescription`, `description`, `howItsMade`, `media`, `technologies`, `deployments`, `demoVideoUrl`, `sourceCodeUrl`, `liveDemoUrl`, `team` display names/profiles, `continuationIntent`, `futurePlans`).
  - Sponsor-specific application data (`justification`, `sourceLinks`, `feedback`, `productRating`) and judging are strictly isolated to applications addressed to `{sponsorId}` — sponsors **never** see participant emails or other sponsors' applications/feedback.
- **Category Assignment vs. Scoring:**
  - Participants select sponsors only, **never** prize categories.
  - Sponsor staff assign their own active `sponsor_prizes` categories to `submitted_applications` (`sponsor_category_assignments`), respecting `sponsors.allow_multiple_prizes`.
  - Judging `score` (`0.00`–`100.00`) in `sponsor_reviews` is independent of the participant's `product_rating` (`1`–`10`).

---

## 2. Sponsor Dashboard Endpoints

Base prefix: `E` = `/api/v1/events/{eventId}`, `S` = `/api/v1/events/{eventId}/sponsor/{sponsorId}`.  
All endpoints require `Cookie: __Host-hackathon_session=...`. Unsafe methods require `X-CSRF-Token` and `Origin`.

### 2.1 `GET /api/v1/events/{eventId}/sponsor/assignments`
- **Access:** `SPONSOR`
- **Response (`200 OK`):** List of sponsor organizations assigned to the current user (`id`, `slug`, `name`, `allowMultiplePrizes`).

### 2.2 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/overview`
- **Response (`200 OK`):**
  ```json
  {
    "totalApplications": 45,
    "unassignedCount": 12,
    "reviewedCount": 30,
    "byPrize": [
      { "prizeId": "uuid", "title": "Best AI Agent", "assignedCount": 20, "reviewedCount": 15 }
    ]
  }
  ```

### 2.3 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/applications`
- **Query Params:** `q` (search), `prizeId` (UUID or `UNASSIGNED`), `reviewStatus` (`REVIEWED` | `UNREVIEWED`), `page` (default 1), `limit` (default 25, max 100).
- **Response (`200 OK`):** Paginated list of latest eligible `submitted_applications` summaries (project name, slug, track, team name, assigned `prizeIds`, reviewer status).

### 2.4 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/applications/{applicationId}`
- **Response (`200 OK`):** Submitted project public fields, team display names, `justification`, `sourceLinks`, `feedback`, `productRating`, assigned `prizeIds`, and submitted media asset IDs.

### 2.5 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/applications/{applicationId}/assets/{assetId}`
- **Response (`200 OK`):** Short-lived authorized delivery URL (`Cache-Control: no-store`) for an asset referenced in that submission.

### 2.6 `PUT /api/v1/events/{eventId}/sponsor/{sponsorId}/applications/{applicationId}/categories`
Assign sponsor prize categories to a submitted application.
- **Request Body:** `{ "prizeIds": ["uuid-1", "uuid-2"] }` (empty array allowed if no `sponsor_reviews` or `awards` exist for removed categories).
- **Rules:** Validates all `prizeIds` belong to `{sponsorId}` and are `active`; enforces `allow_multiple_prizes` (`<= 1` if `false`).
- **Response (`200 OK`):** `{ "applicationId": "...", "prizeIds": ["uuid-1", "uuid-2"] }`
- **Errors:** `409 CONFLICT` (cannot remove category with existing reviews/awards), `422 VALIDATION_FAILED` (multiple prizes disallowed or foreign `prizeId`).

### 2.7 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/applications/{applicationId}/reviews`
- **Response (`200 OK`):** Returns the current reviewer's `sponsor_reviews` (and other staff reviews if organizer policy permits).

### 2.8 `PUT /api/v1/events/{eventId}/sponsor/{sponsorId}/applications/{applicationId}/reviews/{prizeId}`
Submit or update a score for an assigned category (`reviewer_id` taken from session).
- **Request Body:**
  ```json
  {
    "score": 87.50,
    "notes": "Strong architecture and clean SDK integration."
  }
  ```
- **Response (`200 OK`):** Returns updated `sponsor_reviews` record.
- **Errors:** `422 VALIDATION_FAILED` (`score` outside `0..100` or `prizeId` not assigned to this application).

### 2.9 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/feedback`
- **Query Params:** `minRating` (1–10), `maxRating` (1–10), `page`, `limit`.
- **Response (`200 OK`):** Paginated `feedback` and `productRating` entries for `{sponsorId}` only.

### 2.10 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/analytics`
- **Response (`200 OK`):**
  ```json
  {
    "totalApplications": 45,
    "averageProductRating": 8.4,
    "ratingHistogram": { "1": 0, "2": 0, "3": 1, "4": 1, "5": 2, "6": 4, "7": 8, "8": 12, "9": 10, "10": 7 },
    "byAssignedPrize": [
      { "prizeId": "uuid", "title": "Best AI Agent", "count": 20 }
    ]
  }
  ```
  *(Note: `averageProductRating` is `null` if 0 applications; `ratingHistogram` always returns all 10 buckets `1..10`.)*

### 2.11 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/projects`
Browse **all** latest eligible submitted projects in the event (full project view for sponsors).
- **Query Params:** `q` (search), `trackId`, `appliedToUs` (`true` | `false`), `page` (default 1), `limit` (default 25, max 100).
- **Response (`200 OK`):** Paginated list of all eligible submitted projects in `{eventId}`.

### 2.12 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/projects/{projectId}`
- **Response (`200 OK`):** Full submitted project details (info, media, technologies, deployments, video, team display names/profiles, `continuationIntent`, `futurePlans`) + `{sponsorId}`'s own application if the project applied to `{sponsorId}` (never participant emails or other sponsors' applications/feedback).

### 2.13 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/projects/{projectId}/assets/{assetId}`
- **Response (`200 OK`):** Short-lived authorized delivery URL (`Cache-Control: no-store`) for an asset referenced in that project's latest eligible submission.

### 2.14 `GET /api/v1/events/{eventId}/sponsor/{sponsorId}/exports/applications`
- **Response (`200 OK`):** `Content-Type: text/csv; charset=utf-8`, `Content-Disposition: attachment; filename="sponsor-applications.csv"`.
- **Security:** Escapes cells starting with `=`, `+`, `-`, `@`, `\t`, or `\r` to prevent CSV formula injection. Audited in `audit_logs`.

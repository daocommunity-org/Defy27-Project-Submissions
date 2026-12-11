# 08 — Submissions, Lifecycle and Versioning

## 1. Event Phases & Authoritative Clock

Event phases are derived from `events` timestamps stored in UTC (`timestamptz`) and displayed in `events.timezone` (default `Asia/Kolkata`):
- **Opening timestamps** (`team_open`, `submission_open`) are **inclusive** (`now >= open`).
- **Closing deadlines** (`team_deadline`, `submission_deadline`) are **exclusive** (`now < deadline`).
- **Authoritative Clock:** Always use the **PostgreSQL database clock** (`now()`), never client clocks or uncalibrated app-server clocks.
- **Synchronous Enforcement:** Deadline and lock checks are enforced synchronously inside write transactions. Scheduled jobs only materialize display statuses, never enforce security.

---

## 2. Draft vs. Immutable Submission Versioning

- **Non-Destructive Resubmission:** Editing a draft after a successful submission **never** modifies or invalidates the previously submitted version.
- **Latest Valid Pointer:** `projects.latest_submission_id` points to the latest valid immutable `submissions` row. Judges and sponsors see **only** the latest valid submitted version, never unsubmitted draft edits.
- **Freeze at Deadline:** At `submission_deadline`, drafts with no `latest_submission_id` are ineligible. Projects with a valid prior submission remain eligible even if post-submit draft edits are incomplete.
- **Disqualification:** `projects.disqualified_at` is an independent eligibility flag with an audited `disqualification_reason`, reversible by `ADMIN`. Historical snapshots remain intact.

---

## 3. Atomic Finalization & Idempotency

### 3.1 `POST /api/v1/events/{eventId}/projects/{projectId}/submit`
Finalize the current draft into an immutable `submissions` version.

- **Access:** Team `LEADER` only (`PARTICIPANT` with `team_members.role = LEADER`).
- **Required Headers:**
  - `Cookie: __Host-hackathon_session=...`
  - `X-CSRF-Token: <token>`
  - `Origin: <trusted-origin>`
  - `If-Match: "revision-<N>"` (`428` if missing, `409` if stale)
  - `Idempotency-Key: <client-uuid-or-key>` (`400` if missing)
- **Request Body:** (Client **cannot** supply a project snapshot; server builds it from locked DB state)
  ```json
  {
    "rulesVersion": "2026-1",
    "publicationConsent": true
  }
  ```
- **Transactional Execution Order:**
  1. Lock `event_access` → `teams` → `projects` (`FOR UPDATE`).
  2. Check `idempotency_keys` for `(user_id, scope, key)`:
     - Same key + identical `request_hash` → return stored `response_status` and `response_body` immediately (no duplicate version).
     - Same key + different `request_hash` → return `409 CONFLICT` (`IDEMPOTENCY_CONFLICT`).
  3. Re-verify active `event_access`, `LEADER` role, `projects.locked_at IS NULL`, `projects.disqualified_at IS NULL`, `events.submission_open <= db_now < events.submission_deadline`, `rulesVersion == events.rules_version`, and `publicationConsent === true`.
  4. Verify `team_members` count ∈ `[min_team_size, max_team_size]`.
  5. Run full final validation across all 7 sections and verify all attached `media_assets` are `READY` and `deleted_at IS NULL`.
  6. Insert `submissions` (`version = max + 1`, versioned JSONB `snapshot`, unique `confirmation_code`), `submitted_applications`, and `submission_assets`.
  7. Update `projects.latest_submission_id` and `projects.updated_at`.
  8. Insert `outbox` event (`SUBMISSION_CONFIRMED`) for async confirmation email to all roster members (email failure never rolls back submission).
  9. Store result in `idempotency_keys` and commit.
- **Response (`201 Created`):**
  ```json
  {
    "submissionId": "dd0e8400-e29b-41d4-a716-446655440020",
    "version": 2,
    "confirmationCode": "SUB-2026-AB12CD",
    "submittedAt": "2026-12-11T12:00:00Z",
    "projectId": "aa0e8400-e29b-41d4-a716-446655440000",
    "revision": 42,
    "status": "SUBMITTED"
  }
  ```
- **Errors:** `403 FORBIDDEN` (not leader or past deadline), `409 CONFLICT` (stale revision or idempotency mismatch), `422 VALIDATION_FAILED` (incomplete sections/assets/team size/rulesVersion), `428 PRECONDITION_REQUIRED` (missing `If-Match`).

---

## 4. Submission History Endpoints

### 4.1 `GET /api/v1/events/{eventId}/projects/{projectId}/submissions`
- **Access:** Own team member.
- **Query Params:** `page` (default 1), `limit` (default 25, max 100).
- **Response (`200 OK`):** Paginated list of submission version summaries (`submissionId`, `version`, `confirmationCode`, `submittedAt`, `submittedBy`, `rulesVersion`).

### 4.2 `GET /api/v1/events/{eventId}/projects/{projectId}/submissions/{version}`
- **Access:** Own team member.
- **Response (`200 OK`):** Full immutable `snapshot` and confirmation metadata for `{version}`.
- **Errors:** `404 NOT_FOUND` if version does not exist.

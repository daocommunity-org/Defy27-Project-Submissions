# 05 — Teams and Membership

## 1. Team Rules & Invariants

- **One Team per Event:** A `PARTICIPANT` may create or belong to at most **one** team per event (enforced by `UNIQUE(event_id, user_id)` on `team_members`).
- **Team Name:** 3–50 Unicode characters, trimmed. Uniqueness per event is configurable by the admin (default: **not unique**).
- **Team Size:** Controlled by `events.min_team_size` (default `1`) and `events.max_team_size`. Solo teams are valid at submission only if `min_team_size = 1`.
- **Invite Code:**
  - Cryptographically random, recommended 8 case-insensitive alphanumeric characters.
  - Stored as an HMAC lookup digest (`invite_digest`) and AEAD-encrypted display value (`invite_ciphertext`).
  - Rotating the code immediately invalidates the old code.
  - **Never** exposed in public APIs, logs, or exports.
- **Leadership:**
  - Creating a team sets the creator as `LEADER`.
  - Every non-archived, non-empty team has **exactly one** `LEADER`.
  - A `LEADER` cannot leave while other members remain; they must transfer leadership first.
  - When the last member leaves, the team (`teams.archived_at`) and its draft are archived.
- **Freeze Cutoff:** Team membership changes (create, join, leave, remove, archive) stop at `events.team_deadline` OR the team's first valid submission, whichever comes first. Admin may execute audited exceptional overrides without altering historical submission snapshots.
- **Immediate Access Revocation:** Removed/leaving members lose project access immediately, including upload initiation.

---

## 2. Concurrency & Locking

All team mutations execute inside a DB transaction following the global lock order:
`event_access` → `teams` → `team_members` → `projects`.
- Joining checks active `event_access`, `PARTICIPANT` role, `team_deadline`, team `archived_at IS NULL`, no existing submission, and `COUNT(team_members) < max_team_size` under row lock.
- Concurrent double-join by the same user or concurrent last-slot joins are serialized; exactly one succeeds, others receive `409 CONFLICT`.

---

## 3. Team API Endpoints

Base prefix: `E` = `/api/v1/events/{eventId}`, `T` = `/api/v1/events/{eventId}/teams/{teamId}`.  
All unsafe methods require `Cookie: __Host-hackathon_session=...`, `X-CSRF-Token`, and trusted `Origin`.

### 3.1 `POST /api/v1/events/{eventId}/teams`
Create a new team.
- **Access:** Active `PARTICIPANT` not currently in a team; within `[team_open, team_deadline)`.
- **Request Body:**
  ```json
  { "name": "Team Nexus" }
  ```
- **Response (`201 Created`):**
  ```json
  {
    "id": "770e8400-e29b-41d4-a716-446655440002",
    "eventId": "660e8400-e29b-41d4-a716-446655440001",
    "name": "Team Nexus",
    "inviteCode": "K9P2M7X4",
    "members": [
      {
        "userId": "550e8400-e29b-41d4-a716-446655440000",
        "displayName": "Alice Builder",
        "avatarUrl": "https://...",
        "role": "LEADER",
        "joinedAt": "2026-12-10T11:00:00Z"
      }
    ],
    "createdAt": "2026-12-10T11:00:00Z"
  }
  ```
- **Errors:** `403 FORBIDDEN` (deadline passed or non-participant), `409 CONFLICT` (already in a team, or duplicate name if uniqueness enabled), `422 VALIDATION_FAILED`.

### 3.2 `GET /api/v1/events/{eventId}/teams/me`
Get the current participant's team, roster, and invite code.
- **Access:** `PARTICIPANT`
- **Response (`200 OK`):** Returns team object (same shape as `201` above) or `null` if not in a team.

### 3.3 `GET /api/v1/events/{eventId}/teams/{teamId}`
- **Access:** Member of `{teamId}` only (cross-team returns `404` or `403`).
- **Response (`200 OK`):** Returns team object including `inviteCode` and `members`.

### 3.4 `POST /api/v1/events/{eventId}/teams/join`
Join an existing team using its invite code.
- **Access:** `PARTICIPANT` without a team; within `[team_open, team_deadline)` and before team's first submission.
- **Rate Limit:** Strictly rate-limited per user/IP to prevent invite code brute-forcing.
- **Request Body:**
  ```json
  { "code": "K9P2M7X4" }
  ```
- **Response (`200 OK`):** Returns the joined team object.
- **Errors:** `403 FORBIDDEN` (deadline/submitted), `404 NOT_FOUND` (invalid code), `409 CONFLICT` (already in a team, or team at `max_team_size`).

### 3.5 `PATCH /api/v1/events/{eventId}/teams/{teamId}`
Rename the team.
- **Access:** `LEADER` of `{teamId}` only.
- **Request Body:** `{ "name": "Team Nexus v2" }`
- **Response (`200 OK`):** Returns updated team object.

### 3.6 `POST /api/v1/events/{eventId}/teams/{teamId}/invite-code/rotate`
Generate a new invite code, immediately invalidating the previous code.
- **Access:** `LEADER` of `{teamId}` only.
- **Request Body:** Empty (`{}`).
- **Response (`200 OK`):** `{ "inviteCode": "R4T8W2N9" }`

### 3.7 `POST /api/v1/events/{eventId}/teams/{teamId}/leave`
Leave the current team.
- **Access:** Any member of `{teamId}` (if `LEADER`, allowed **only** when they are the sole remaining member). Within `[team_open, team_deadline)` and before first submission.
- **Request Body:** Empty (`{}`).
- **Response (`204 No Content`):** Membership removed; if last member, team and draft are archived.
- **Errors:** `409 CONFLICT` (`LEADER_TRANSFER_REQUIRED` if leader tries to leave with other members present; or team already submitted).

### 3.8 `DELETE /api/v1/events/{eventId}/teams/{teamId}/members/{userId}`
Remove a non-leader member from the team.
- **Access:** `LEADER` of `{teamId}` only; within `[team_open, team_deadline)` and before first submission.
- **Response (`204 No Content`):** Member removed; loses project/upload access immediately.
- **Errors:** `409 CONFLICT` (cannot remove `LEADER`, or team already submitted), `404 NOT_FOUND`.

### 3.9 `POST /api/v1/events/{eventId}/teams/{teamId}/transfer-leadership`
Transfer `LEADER` role to another active member of the same team.
- **Access:** Current `LEADER` of `{teamId}` only.
- **Request Body:** `{ "userId": "990e8400-e29b-41d4-a716-446655440003" }`
- **Response (`200 OK`):** Returns updated team object with new `LEADER` and previous leader demoted to `MEMBER`.
- **Errors:** `404 NOT_FOUND` (target user not on team), `422 VALIDATION_FAILED` (cannot transfer to self).

### 3.10 `DELETE /api/v1/events/{eventId}/teams/{teamId}`
Archive an empty or no-submission team.
- **Access:** `LEADER` of `{teamId}` only (when no submission exists).
- **Response (`204 No Content`):** Archives team and draft.
- **Errors:** `409 CONFLICT` (team has submissions or other members).

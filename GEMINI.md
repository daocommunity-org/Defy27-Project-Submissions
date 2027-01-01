# Gemini Instructions — `project_submission`

## Stack

- **Monorepo Layout**: `backend/` holds the Rust crate (`Cargo.toml`, `Cargo.lock`, `src/`, `tests/`, `.cargo/`, `.env.example`); `frontend/` holds the Next.js + TypeScript + Tailwind CSS + shadcn/ui app. Run all `cargo` commands from `backend/`.
- **Crate**: `project_submission` (Rust Edition 2024, in `backend/`)
- **Web / Async / Middleware**: Axum `0.8.9`, Tokio `1.54.1`, Tower `0.5.3`, `tower-http = "0.6.11"`
- **Database / ORM**: SeaORM `2.0.4` (PostgreSQL via `sqlx-postgres`)
- **Auth / Crypto**: `openidconnect = "4.1.0"`, `subtle = "2.6"`, `aes-gcm`, `sha2`, `rand`
- **Validation / JSON**: `serde`, `serde_json`, `validator`

---

## Engineering Workflow (Follow in Order on Every Task)

### 1. Branch
- Never commit directly to `main`; always work on a dedicated feature or fix branch.

### 2. Implement (Libraries First & Strict Modular Architecture)
- **Use established crates & predefined idioms first**: Maximize `tokio`, `tower`, `tower-http`, `axum`, `subtle`, and `openidconnect` primitives (`ServiceBuilder`, `CorsLayer`, `RequestBodyLimitLayer`, `TimeoutLayer`, `SetRequestIdLayer`/`PropagateRequestIdLayer`, `SetResponseHeaderLayer`, `axum::middleware::from_fn_with_state`, `FromRequest`/`FromRequestParts`, `subtle::ConstantTimeEq`) instead of hand-rolling infrastructure or crypto plumbing.
- **Layer flow**: `routes -> handlers -> services -> repositories -> models` (with `config`, `state`, `dto`, `errors`, `middleware`, `utils`).
- **Principle of Least Knowledge (Law of Demeter)**: Every module, handler, service, hook, and component must only talk to its immediate collaborator and receive only the minimal data it needs — never reach through nested internals (`a.b.c.d`) or bypass layers (backend: handlers call services, never repositories/SQL directly; frontend: components call hooks/domain helpers, never Axios/API internals or raw DTO plumbing directly; UI receives only user-facing fields, never internal backend state).
- **One item / one function per file** (even 10 lines) inside `<module>/mod.rs` folders.
  - Keep `mod.rs` lean: **only** `pub mod` and `pub use` re-exports — zero logic, structs, enums, or DB queries (except router composition `router(...)` in `routes/**/mod.rs`).
- **Thin handlers**: Extract HTTP inputs (`State`, `AuthContext`, `ValidatedJson<T>`, `ValidatedQuery<T>`, `ValidatedPath<T>`, `CookieJar`), call `services::v1::*`, return `AppResult<impl IntoResponse>`. Enforce cross-cutting auth/RBAC/CSRF/error rules in Tower/Axum middleware.
- **Standard production best practices by default**: Apply solid, standard production practices across every endpoint even when not explicitly asked (no unnecessary over-engineering, never skip fundamentals): atomic DB transactions with proper row locking (`FOR UPDATE` / savepoints / unique-constraint conflict mapping to `409 CONFLICT`), strict input normalization and validation (trimming, NUL-byte rejection, length/range caps, `#[serde(deny_unknown_fields)]`), consistent camelCase DTOs and `ErrorEnvelope` responses, accurate HTTP status codes (`201`, `200`, `204`, `400`, `401`, `403`, `404`, `409`, `413`, `422`), `Cache-Control: no-store` on authenticated/dynamic routes, and audit logging on state mutations.
- **Environment-aware error handling (fail-closed) & validation**:
  - Use `AppResult<T>` / `AppError` (`src/errors/`) emitting shared `ErrorEnvelope`/`ErrorBody`: `{"error":{"code":"...","message":"...","fields":[...],"requestId":"..."}}`.
  - Default `APP_ENV=production`: return generic, non-leaky messages (no SQL, parse internals, stack traces, or exact auth/CSRF failure hints). `APP_ENV=development` substitutes clear diagnostic messages via `format_error_response` middleware.
  - Use `ValidatedJson<T>`, `ValidatedQuery<T>`, and `ValidatedPath<T>` (`src/middleware/extractors/`) on endpoints (`400 BAD_REQUEST` on parse/unknown fields, `413 PAYLOAD_TOO_LARGE` on streaming limit, `422 VALIDATION_FAILED` with recursive `fields[]`).
- **Minimal entrypoint**: Keep `src/main.rs` minimal (`Config::from_env()`, `connect_db`, `Migrator::up`, `AppState`, `create_router`, `TcpListener`, `axum::serve`).
- **Standard audit columns on all domain tables**: Every mutable table MUST include `created_at` (`timestamptz NOT NULL DEFAULT now()`), `created_by` (`uuid REFERENCES users(id)`, nullable only for system/CLI/self-OAuth rows), `updated_at` (`timestamptz NOT NULL DEFAULT now()`), and `updated_by` (`uuid NULL REFERENCES users(id)`), updating `updated_at` and `updated_by` on every modification. (Append-only/ephemeral tables like `audit_logs`, `sessions`, and `oauth_login_attempts` keep their lifecycle timestamps and actor/user IDs.)
- **Pagination & input limits on all endpoints**:
  - Every collection/list endpoint MUST be paginated (`page >= 1` default `1`, `1 <= limit <= 100` default `25`, `PaginationDto`, `validate_pagination` checking `i64`-safe SQL `OFFSET`, and `q` capped at `<= 200` chars).
  - Every write route MUST attach a tight `RequestBodyLimitLayer` from `src/middleware/http/body_limits.rs` (`64 KiB` standard JSON writes, `256 KiB` rich Markdown JSON, `512 KiB` bulk imports, `4 KiB` body-less `POST` actions, `1 MiB` global ceiling).
  - Every request/query DTO MUST derive `validator::Validate` with explicit max-length caps on all string and array fields (e.g. emails `<= 254`, URLs `<= 2048`, reasons `<= 500`, names `<= 120`, descriptions `<= 2000`, bulk batches `<= 1000`). See [`docs/API.md`](./docs/API.md).

### Canonical Directory & Versioning Layout

Every file MUST live in its exact architectural home (zero loose helper files, zero misplaced utils/validators inside `dto/` or `services/`, zero duplicated structs across layers):

```text
src/
├── bin/                   # Offline CLI binaries (e.g. bootstrap_admin.rs)
├── config/                # AppEnv, Config::from_env()
├── state/                 # AppState (DB pool, Config, OIDC TTL cache)
├── errors/                # AppError, AppResult, FieldError, ErrorEnvelope/ErrorBody, DevErrorContext
├── migrations/            # SeaORM migrations + sql/ scripts
├── models/                # SeaORM entities + enums
├── repositories/          # DB queries/mutations (audit/, auth/, sponsors/)
├── middleware/
│   ├── http/              # apply_http_layers, format_error_response, sanitize_request_id
│   ├── extractors/        # ValidatedJson, ValidatedQuery, ValidatedPath
│   ├── auth/              # AuthContext, verify_csrf_and_origin, require_csrf_middleware
│   └── rbac/              # RolePolicy, check_roles, require_* guards, typed role extractors
├── dto/
│   └── v1/                # Versioned API DTOs (v2/, v3/ mirror this structure)
│       ├── common/        # Shared v1 DTOs (PaginationDto, ReasonRequest)
│       ├── auth/
│       └── admin/         # sponsors/, access/
├── services/
│   ├── common/            # Version-agnostic services (audit/, auth/, bootstrap/)
│   └── v1/                # Versioned API services (mirrors routes/v1, handlers/v1, dto/v1)
│       ├── auth/
│       └── admin/         # sponsors/, access/
├── handlers/
│   └── v1/                # Thin HTTP handlers (auth/, admin/, root, health)
├── routes/
│   └── v1/                # Axum route definitions (auth/, admin/, root, health)
└── utils/
    ├── auth/              # cookies/, crypto/, google/
    ├── db/                # connect, escape_like, is_unique_violation
    ├── serde/             # Reusable serde helpers (nullable_string)
    └── validation/        # Reusable validators (http_url, optional_http_url, pagination, role_sponsor)
```

- **Strict placement guardrails**:
  - **Versioned layers (`v1/`, `v2/`, ...)**: `routes/v1/`, `handlers/v1/`, `services/v1/`, `dto/v1/` (shared v1 DTOs go in `dto/v1/common/`).
  - **Never** put serde/validation/utility functions inside `dto/` or `services/`.
  - **Never** leave loose `.rs` files at `src/` root (except `main.rs`/`lib.rs`) or `src/middleware/` root.
  - **Never** duplicate structs or helper functions across modules — extract to `errors/`, `dto/v1/common/`, `services/common/`, or `utils/`.

### 3. Threat-Model & Harden (Security First)
- Security is the primary concern on every change.
- After every edit, ask: *"What are all the ways a malicious user could exploit or manipulate this?"*
- Check and harden against:
  - Auth/session bypass, cookie name/flag mismatches, revoked/disabled/expired sessions, cross-user binding mismatches, dual-role ambiguity
  - CSRF, `Origin`/`Referer` prefix or subdomain spoofing, duplicate header smuggling, non-UTF-8 headers
  - Timing side-channels on token/hash/nonce comparisons (always use `subtle`-backed `ct_eq`)
  - Replay attacks and TOCTOU races (atomic updates / `FOR UPDATE` locking inside transactions)
  - IDOR / cross-tenant access, privilege escalation, mass assignment / unknown fields (`#[serde(deny_unknown_fields)]` + `validator::Validate`)
  - SQL, header, or cookie injection, open redirects, permanent JWKS caching, and secret/SQL/error leakage (`Debug` redaction + fail-closed production errors)

### 4. Write Clean, Modular & Adversarial Tests
- Keep tests cleanly organized under `tests/`:
  - Shared helpers: `tests/common/` (lean `mod.rs` + `config.rs`, `db.rs`, `http.rs`, `fixtures.rs`)
  - Focused suites: `errors_and_validation.rs`, `auth_utils.rs`, `auth_repositories.rs`, `api_routes.rs`, `security_adversarial.rs`
- **Broad, realistic scenario coverage**: Test every feature thoroughly across happy paths, real PostgreSQL transaction behavior, **concurrency & race-condition conflicts** (parallel `tokio::join!` tasks against real DB rows proving `FOR UPDATE` locks and unique constraints prevent over-capacity joins, duplicate creates/renames, or lost updates), RBAC/IDOR/CSRF/session-revocation abuse, boundary & malformed-input validation, event-window/state-transition edge cases, and `APP_ENV=production` vs `APP_ENV=development` error redaction (plus middleware headers/limits/CORS).
- **Strict DB isolation**: Rolled-back SeaORM transactions for repository tests; UUID-scoped fixtures with reverse-FK `cleanup` for HTTP tests.
- **Test Integrity Rule**: Never weaken assertions or bend production code just to satisfy a failing test. Fix production code only when logic is genuinely buggy; fix a test only when its expectation or setup is logically wrong.

### 5. Document & Verify Locally
- Add `//!` module docs and `///` item docs to all public items under `src/`.
- Update `README.md` in every touched `src/**` subfolder and `tests/README.md`.
- Run the full verification suite locally (see [Verification](#verification)) with zero errors and zero warnings.

### 6. Open / Update PR & Spawn Subagent Review
- Push the feature branch and open or update a PR with a clean, structured, accurate description.
- **Always spawn a subagent** after raising or updating a PR to independently review the PR diff for security vulnerabilities, edge cases, architecture violations, and test quality. Fix any valid findings and push.

### 7. Wait for CI/CD Green
- Always wait for every CI/CD check (`rustfmt`, `clippy`, `check`, `test`, `rustdoc`, `markdownlint`, relative link check, `cargo-audit`) to finish before concluding.
- If any check fails, diagnose, fix, push, and re-verify until all checks pass.

---

## Current Endpoints (v1)

| Method | Path | Handler | Response |
| :--- | :--- | :--- | :--- |
| `GET` | `/` and `/api/v1` | `root_handler` | `200 OK` (`text/plain`), `"Root Handler"` |
| `GET` | `/health` and `/api/v1/health` | `health_handler` | `200 OK` (`{"status":"ok","database":"connected"}`) or `503` |
| `GET` | `/api/v1/auth/google/start` | `google_start_handler` | `302 Found` to Google OIDC + `oauth_bind` cookie (or `503`) |
| `GET` | `/api/v1/auth/google/callback` | `google_callback_handler` | `303 See Other` to `<FRONTEND_ORIGIN>/<role>` + session cookie (or `/login?error=ACCESS_DENIED\|LOGIN_FAILED`) |
| `GET` | `/api/v1/auth/me` | `me_handler` | `200 OK` `MeResponse` (`user`, `role`, optional `sponsorId`) (or `401`) |
| `GET` | `/api/v1/auth/csrf` | `csrf_handler` | `200 OK` `CsrfResponse` (`csrfToken`) (or `401`) |
| `POST` | `/api/v1/auth/logout` | `logout_handler` | `204 No Content`, `Cache-Control: no-store` (`require_csrf_middleware`; revokes current session, clears cookie) |
| `POST` | `/api/v1/auth/logout-all` | `logout_all_handler` | `204 No Content`, `Cache-Control: no-store` (`require_csrf_middleware`; revokes all user sessions, clears cookie) |
| `GET` | `/api/v1/users/me` | `get_my_profile_handler` | `200 OK` `MyProfileDto` (all roles, `Cache-Control: no-store`; `sponsor` org when `SPONSOR`) or `401` |
| `PATCH` | `/api/v1/users/me` | `update_my_profile_handler` | `200 OK` `MyProfileDto` (all roles + CSRF + `FOR UPDATE` + audit log) |
| `GET` | `/api/v1/users/{user_id}` | `get_public_profile_handler` | `200 OK` `PublicProfileDto` (public, `Cache-Control: no-store`; omits `email`) or `404` |
| `GET` | `/api/v1/event` | `get_event_handler` | `200 OK` `EventSettingsDto` (`Cache-Control: no-store`, public; omits actor UUIDs) or `404` |
| `PATCH` | `/api/v1/admin/event` | `update_event_handler` | `200 OK` `AdminEventSettingsDto` (root `ADMIN` only + CSRF + audit log; `min=4`/`max=6` defaults, mandatory `showcaseReleaseAt >= endAt`) |
| `POST` | `/api/v1/media/images` | `upload_image_handler` | `201 Created` `MediaUploadResponse` (auth + CSRF; magic-byte PNG/JPEG/WebP, max `5 MiB`, R2/S3) |
| `POST` | `/api/v1/media/videos` | `upload_video_handler` | `201 Created` `MediaUploadResponse` (auth + CSRF; magic-byte MP4/WebM, max `50 MiB`, R2/S3) |
| `POST` | `/api/v1/teams` | `create_team_handler` | `201 Created` `TeamDetailDto` (`PARTICIPANT` + CSRF + event window; leader sees `joinCode`) |
| `GET` | `/api/v1/teams/me` | `get_my_team_handler` | `200 OK` `TeamDetailDto` (`PARTICIPANT`; `joinCode` leader-only; works after `endAt`) or `404` |
| `POST` | `/api/v1/teams/join` | `join_team_handler` | `200 OK` `TeamDetailDto` (`PARTICIPANT` + CSRF + event window; `FOR UPDATE` size cap) |
| `POST` | `/api/v1/teams/leave` | `leave_team_handler` | `204 No Content` (`PARTICIPANT` + CSRF + event window; disbands if solo leader) |
| `PATCH` | `/api/v1/teams/{team_id}` | `update_team_handler` | `200 OK` `TeamDetailDto` (leader + CSRF + event window; rename / rotate code / transfer leadership) |
| `DELETE` | `/api/v1/teams/{team_id}/members/{user_id}` | `remove_team_member_handler` | `204 No Content` (leader + CSRF + event window; removes member) |
| `DELETE` | `/api/v1/teams/{team_id}` | `disband_team_handler` | `204 No Content` (leader + CSRF + event window; cascades memberships) |
| `GET` | `/api/v1/admin/teams` | `list_admin_teams_handler` | `200 OK` paginated `ListAdminTeamsResponse` (`OC` / `ADMIN`; full team details + join codes + members) |
| `GET` | `/api/v1/admin/teams/{team_id}` | `get_admin_team_handler` | `200 OK` `AdminTeamDto` (`OC` / `ADMIN`) or `404` |
| `POST` | `/api/v1/projects` | `create_project_handler` | `201 Created` `ProjectDetailDto` (`PARTICIPANT` + team + CSRF + event window; `DRAFT`, `revision: 0`) |
| `GET` | `/api/v1/projects/me` | `get_my_project_handler` | `200 OK` `ProjectDetailDto` (`PARTICIPANT`; includes `completion` checklist) or `404` |
| `PATCH` | `/api/v1/projects/me` | `update_my_project_handler` | `200 OK` `ProjectDetailDto` (`PARTICIPANT` + CSRF + `expectedRevision` + event window; `256 KiB`) |
| `POST` | `/api/v1/projects/me/submit` | `submit_my_project_handler` | `200 OK` `ProjectDetailDto` (`PARTICIPANT` + CSRF + team size + readiness check; `DRAFT -> SUBMITTED`) |
| `GET` | `/api/v1/sponsor/projects` | `list_sponsor_projects_handler` | `200 OK` paginated `ListSponsorProjectsResponse` (`SPONSOR`; all `SUBMITTED`, own-org `mySponsorApplications` only) |
| `GET` | `/api/v1/sponsor/projects/{project_id}` | `get_sponsor_project_handler` | `200 OK` `SponsorProjectDetailDto` (`SPONSOR`; no emails, own-org apps only) or `404` |
| `GET` | `/api/v1/admin/projects` | `list_admin_projects_handler` | `200 OK` paginated `ListAdminProjectsResponse` (`OC` / `ADMIN`; all statuses) |
| `GET` | `/api/v1/admin/projects/{project_id}` | `get_admin_project_handler` | `200 OK` `AdminProjectDetailDto` (`OC` / `ADMIN`; emails, all sponsor apps, awards) or `404` |
| `POST` | `/api/v1/admin/projects/{project_id}/awards` | `assign_project_award_handler` | `201 Created` `ProjectAwardDto` (root `ADMIN` only + CSRF + `SUBMITTED` check + audit log) |
| `DELETE` | `/api/v1/admin/projects/{project_id}/awards/{prize_id}` | `remove_project_award_handler` | `204 No Content` (root `ADMIN` only + CSRF + audit log) |
| `POST` | `/api/v1/admin/projects/{project_id}/disqualify` | `disqualify_project_handler` | `200 OK` `AdminProjectDetailDto` (root `ADMIN` only + CSRF + reason + audit log) |
| `POST` | `/api/v1/admin/projects/{project_id}/reinstate` | `reinstate_project_handler` | `200 OK` `AdminProjectDetailDto` (root `ADMIN` only + CSRF + reason + audit log) |
| `GET` | `/api/v1/showcase/projects` | `list_showcase_projects_handler` | `200 OK` paginated `ListShowcaseProjectsResponse` (public after `showcaseReleaseAt`; `SUBMITTED` + awards) |
| `GET` | `/api/v1/showcase/projects/{slug}` | `get_showcase_project_handler` | `200 OK` `ShowcaseProjectDetailDto` (public after `showcaseReleaseAt`; no emails/feedback) or `404` |
| `GET` | `/api/v1/sponsors` | `list_public_sponsors_handler` | `200 OK` paginated `ListPublicSponsorsResponse` (public; omits audit columns) |
| `GET` | `/api/v1/sponsors/{sponsor_id}` | `get_public_sponsor_handler` | `200 OK` `PublicSponsorDetailDto` (public; sponsor org + `SPONSOR` tracks & prizes) or `404` |
| `GET` | `/api/v1/sponsor/stats` | `get_sponsor_stats_handler` | `200 OK` `SponsorStatsResponse` (`SPONSOR`; org-scoped submitted counts & avg `feedbackRating`) |
| `GET` | `/api/v1/sponsor/projects/export` | `export_sponsor_projects_handler` | `200 OK` `text/csv` (`SPONSOR`; submitted projects + own-org apps/feedback, formula-safe) |
| `GET` | `/api/v1/admin/stats` | `get_admin_stats_handler` | `200 OK` `AdminStatsResponse` (`OC` / `ADMIN`; `oc` allowlist counts omitted for `OC`) |
| `POST` | `/api/v1/admin/teams/{team_id}/transfer-leader` | `admin_transfer_team_leader_handler` | `200 OK` `AdminTeamDto` (root `ADMIN` + CSRF + reason + audit log; bypasses event window) |
| `DELETE` | `/api/v1/admin/teams/{team_id}` | `admin_disband_team_handler` | `204 No Content` (root `ADMIN` + CSRF + reason + audit log; cascades team/project) |
| `POST` | `/api/v1/admin/users/{user_id}/disable` | `disable_user_handler` | `200 OK` `AdminUserStatusDto` (root `ADMIN` + CSRF + reason; revokes all sessions) |
| `POST` | `/api/v1/admin/users/{user_id}/enable` | `enable_user_handler` | `200 OK` `AdminUserStatusDto` (root `ADMIN` + CSRF + reason; old sessions stay dead) |
| `GET` | `/api/v1/admin/exports/teams` | `export_teams_handler` | `200 OK` `text/csv` (`OC` / `ADMIN`; teams + members + emails, formula-safe) |
| `GET` | `/api/v1/admin/exports/projects` | `export_projects_handler` | `200 OK` `text/csv` (`OC` / `ADMIN`; all projects + awards + status, formula-safe) |
| `GET` | `/api/v1/tracks` | `list_tracks_handler` | `200 OK` paginated `ListTracksResponse` (public, `Cache-Control: no-store`) |
| `GET` | `/api/v1/tracks/{track_id}` | `get_track_handler` | `200 OK` `TrackDto` (public, `Cache-Control: no-store`) or `404` |
| `POST` | `/api/v1/admin/tracks` | `create_track_handler` | `201 Created` `TrackDto` (root `ADMIN` only + CSRF + audit log) |
| `PATCH` | `/api/v1/admin/tracks/{track_id}` | `update_track_handler` | `200 OK` `TrackDto` (root `ADMIN` only + CSRF + `FOR UPDATE` + audit log) |
| `DELETE` | `/api/v1/admin/tracks/{track_id}` | `delete_track_handler` | `204 No Content` (root `ADMIN` only + CSRF; cascades prizes + audit log) |
| `POST` | `/api/v1/admin/tracks/{track_id}/prizes` | `create_track_prize_handler` | `201 Created` `TrackPrizeDto` (root `ADMIN` only + CSRF + audit log) |
| `PATCH` | `/api/v1/admin/tracks/{track_id}/prizes/{prize_id}` | `update_track_prize_handler` | `200 OK` `TrackPrizeDto` (root `ADMIN` only + CSRF + audit log) |
| `DELETE` | `/api/v1/admin/tracks/{track_id}/prizes/{prize_id}` | `delete_track_prize_handler` | `204 No Content` (root `ADMIN` only + CSRF + audit log) |
| `GET` | `/api/v1/admin/sponsors` | `list_sponsors_handler` | `200 OK` paginated `ListSponsorsResponse` (`OC` / `ADMIN`, `Cache-Control: no-store`) |
| `GET` | `/api/v1/admin/sponsors/{sponsor_id}` | `get_sponsor_handler` | `200 OK` `SponsorDto` or `404` (`OC` / `ADMIN`, `Cache-Control: no-store`) |
| `POST` | `/api/v1/admin/sponsors` | `create_sponsor_handler` | `201 Created` `SponsorDto` (root `ADMIN` only + CSRF + audit log) |
| `PATCH` | `/api/v1/admin/sponsors/{sponsor_id}` | `update_sponsor_handler` | `200 OK` `SponsorDto` (root `ADMIN` only + CSRF + audit log) |
| `GET` | `/api/v1/admin/access` | `list_access_handler` | `200 OK` role-scoped `ListAccessResponse` (`OC` / `ADMIN`; `OC` cannot see/filter `OC`) |
| `POST` | `/api/v1/admin/access` | `create_access_handler` | `201 Created` `AccessEntryDto` (`OC`: `PARTICIPANT`/`SPONSOR`; `ADMIN`: also `OC`; `SPONSOR` requires existing `sponsorId`) |
| `POST` | `/api/v1/admin/access/import` | `import_access_handler` | `200 OK` `ImportAccessResponse` (`OC` / `ADMIN`; bulk `PARTICIPANT`, 1..=1000, `dryRun` supported) |
| `PATCH` | `/api/v1/admin/access/{access_id}/email` | `update_access_email_handler` | `200 OK` `AccessEntryDto` (unbound active entries only, `OC` / `ADMIN` + CSRF) |
| `PATCH` | `/api/v1/admin/access/{access_id}` | `update_access_role_handler` | `200 OK` `AccessEntryDto` (root `ADMIN` only + CSRF; revokes active sessions) |
| `POST` | `/api/v1/admin/access/{access_id}/revoke` | `revoke_access_handler` | `200 OK` `AccessEntryDto` (`OC` / `ADMIN` + CSRF; revokes active sessions) |
| `POST` | `/api/v1/admin/access/{access_id}/restore` | `restore_access_handler` | `200 OK` `AccessEntryDto` (`OC` / `ADMIN` + CSRF; old sessions stay dead) |

---

## Frontend Guidelines (`frontend/`)

- **Stack**: Next.js (App Router), TypeScript (`strict: true`), Tailwind CSS v4 (`@theme inline`), `tw-animate-css`, `shadcn/ui`, `lucide-react`, `axios`, `@tanstack/react-query`. Dev/start servers run on `http://localhost:5173` (`-p 5173`) to match `backend`'s `FRONTEND_ORIGIN`.
- **Global CSS Color Tokens Only**:
  - ALL colors MUST come from `frontend/src/app/globals.css` semantic tokens (`bg-background`, `bg-card`, `bg-popover`, `bg-muted`, `bg-secondary`, `bg-accent`, `bg-primary`, `bg-destructive`, `text-foreground`, `text-muted-foreground`, `text-primary`, `text-primary-foreground`, `text-destructive`, `border-border`, `ring-ring`, `text-info`/`text-success`/`text-warning`/`text-error`).
  - **NEVER** hardcode hex/rgb/hsl colors in components or use arbitrary Tailwind palette colors (`bg-purple-*`, `bg-indigo-*`, `bg-slate-*`, `bg-zinc-*`, `from-*-*`).
- **Typography**:
  - **Ubuntu** (`--font-ubuntu` via `next/font/google`, weights `300`, `400`, `500`, `700`) is the sole UI font across the entire website. Prefer weights `400` and `500` (`600` sparingly for rare emphasis; avoid heavy `700` slabs).
  - **Ubuntu Mono** (`--font-ubuntu-mono`, weights `400`, `700`) is used for indices, join codes, contract addresses, slugs, and code snippets, always with `tabular-nums`.
  - Sentence case everywhere — no `uppercase tracking-wider` labels.
- **Anti-AI-Slop & `unslop` UI Discipline**:
  - **Always read and apply the `unslop` skill** before designing or refining any page or layout.
  - Use **ETHGlobal Showcase & Project Submissions** as the layout and component inspiration (asymmetric editorial splits, full-viewport app shells with 240px sidebars, crisp 1px hairlines, `tabular-nums` indices, generous breathing room — never generic floating boxy cards in an empty void), while keeping **100% Defy '27 `globals.css` color tokens** and **Ubuntu / Ubuntu Mono**.
  - **User-facing copy only**: **NEVER** expose internal architecture, security mechanics, or backend enums in visible UI text (no `allowlist`, `OIDC`, `HttpOnly`, `CSRF`, raw database UUIDs, or `PARTICIPANT/SPONSOR/OC/ADMIN` enum lists). Keep copy concise, human, sentence-case, and free of trailing periods on headings, buttons, and short labels.
  - **No raw storage/media URLs in UI**: Upload fields (avatars, logos, covers, gallery screenshots) MUST render only the visual preview plus `Upload`/`Replace`/`Remove` controls — never show bucket/R2/MinIO URLs, object keys, or user UUIDs in inputs or labels.
  - **Dirty-state save gating**: Every edit form (`Profile`, `Team rename`, `Project draft`, and future Admin/OC/Sponsor forms) MUST compute `isDirty` against persisted server values and keep its Save/Update button `disabled` when no changes have been made.
  - **Slim chrome, full-width workspace & flat editorial layout (no boxy cards)**: Keep sidebars slim (`w-52`, `h-8` nav rows) and page headers compact (`py-4`). Utilize the full fluid workspace width (`w-full px-6 sm:px-8`) flush from the sidebar across headers and main content — never shrink portal pages into narrow centered `mx-auto max-w-3xl` / `max-w-6xl` columns with dead margins. Use flat open-canvas sections separated by quiet `1px` hairlines (`border-b`, `divide-y`, `divide-x`) instead of wrapping every section in `rounded-sm border bg-card p-6` boxes.
  - **Confirmation dialogs on critical operations**: Gate ALL delete/remove and high-impact or persistent update actions behind a clean `<Dialog>` confirmation with `disabled`, `aria-busy`, and `Loader2` — including removing uploaded images (avatars, logos, covers, screenshots), removing contract deployments or filled sponsor track applications, `Save profile`, `Rename team`, `Sign out all devices`, `Leave team`, `Disband team`, `Remove member`, `Transfer leadership`, `Rotate invite code`, `Submit project`, and future Admin/OC destructive actions. Keep the dialog open with inline error feedback if the action fails.
  - **Button sizing, hierarchy & placement**: `default` buttons are `h-9 px-4` (aligned flush with `h-9` inputs), `sm` inline buttons are `h-8 px-3`, and `lg` buttons are `h-10 px-5` — never use cramped `h-7 px-2.5` buttons or stack mismatched-width floating buttons awkwardly. Align action bars consistently (`gap-3`, balanced horizontal or full-width stacking inside narrow columns).
  - **Intentional ergonomic placement**: Place buttons, filters, and controls where users naturally expect and reach them — primary creation/export CTAs in the top-right `PageHeader` actions slot, search/filter bars directly above the table they filter, pagination directly below the table, inline row actions aligned on the right edge of each row, form submit buttons flush-left in the form footer separated by a `1px` hairline, and destructive actions clearly separated from primary actions. Never scatter controls arbitrarily.
  - **NO** purple/indigo/rainbow gradients, **NO** gradient text, **NO** glowing blur blobs, **NO** glassmorphism clutter, **NO** emoji labels or decorative sparkle icons (use `lucide-react` at 16px, stroke 1.5, taking text-role color), **NO** pulsing animations on static badges, **NO** `transition-all` (name `transition-colors` or `transition-[transform,opacity]`).
  - Use `#39ff14` (`--primary`) with discipline: primary CTA buttons (`bg-primary text-primary-foreground`), subtle signature indicators, active highlights, and focus rings — never smeared across large backgrounds or paragraphs.
- **Slight-to-Medium Retro Craft**:
  - Crisp `rounded-sm` (`4px` via `--radius: 0.25rem`) control/surface geometry, square `size-2 bg-primary` brand mark, bracketed `Ubuntu Mono` `tabular-nums` indices (`[01]`, `[02]`, `[03]`), and flat 0-blur hard offset on primary CTAs (`shadow-[3px_3px_0_0_var(--accent)]` with tactile `active:translate-x-[1px] active:translate-y-[1px]`).
  - Keep retro strictly restrained so readability stays sharp: **NO** square grid boxes or patterned backgrounds (use solid `--background`), **NO** CRT scanlines over text, **NO** glitch effects, **NO** pixel fonts, **NO** fuzzy neon glows.
- **Loading, Error & Disabled States**:
  - Always use shape-matched `<Skeleton>` loaders (`rounded-sm`, via `loading.tsx` and inline query pending states) for every async region — never blank screens or plain `"Loading..."` text placeholders.
  - Every in-flight button/action MUST be `disabled` (`disabled:cursor-not-allowed disabled:opacity-50`) with `aria-busy="true"`, a 16px `Loader2` (`animate-spin`, stroke 1.5) icon, and a stable label (never `"Signing out..."` / `"Saving..."` text-only loaders). Prevent double-clicks during OAuth redirects and mutations.
  - **Proper error pages & states**: maintain branded `src/app/not-found.tsx` (`404`) and `src/app/error.tsx` (error boundary with `reset` recovery), plus clean inline `role="alert"` error states with clear retry/navigation actions and user-facing copy only (never raw stack traces or backend internals).
  - **User-facing least knowledge (concealment)**: never reveal restricted routes, roles, or internal failure reasons to unauthorized users. Visiting a portal/route outside your role (e.g., a participant opening `/admin`, `/oc`, or `/sponsor`) or an inaccessible resource MUST render `notFound()` (`[404] Page not found`) instead of `"Access denied"`; unauthenticated visits to staff portals (`/admin`, `/oc`) also render `notFound()`. Never render the restricted portal's title or sidebar before the role check passes.
- **HTTP Layer (`axios` + Interceptors)**:
  - Use the single configured Axios instance (`src/lib/api/axios.ts`) with `baseURL`, `withCredentials: true`, and `headers: { Accept: "application/json" }`.
  - **Request interceptor**: attaches `X-CSRF-Token` on unsafe methods (`POST`, `PATCH`, `PUT`, `DELETE`) via singleflight `getCsrfToken()` and removes `Content-Type` for `FormData` uploads so the browser sets the multipart boundary.
  - **Response error interceptor**: normalizes backend `ErrorEnvelope`, `X-Request-Id`, and `Retry-After` into `ApiError`, and coalesces one automatic retry on `403 CSRF_INVALID` via generation-guarded `refreshCsrfToken(failedToken)`.
  - Use a separate bare `csrfClient` (no interceptors) inside `src/lib/api/csrf.ts` to prevent infinite recursion. **Never** call raw `fetch()` directly in components or hooks.
- **Server State (`@tanstack/react-query`)**:
  - All API reads and mutations go through TanStack Query hooks in `src/hooks/queries/` and `src/hooks/mutations/` with centralized keys in `src/lib/query/keys.ts`.
  - **Never** fetch API data with manual `useEffect` + `useState` state machines.
  - Invalidate or clear relevant query caches on mutations (e.g., `queryClient.clear()` + `clearCsrfToken()` on logout).
- **Server vs. Client Components (RSC-First)**:
  - Default every `layout.tsx` and `page.tsx` to a **React Server Component**.
  - Push `"use client"` down to the smallest interactive leaf component (forms, TanStack Query hooks, `useSearchParams`, event handlers).
- **App Router Route Groups (`frontend/src/app/`)**:
  - Group portals using parenthesized route groups (URLs stay clean without group names):
    - `(public)/` — public pages (`/`, `/showcase`, `/tracks`, `/sponsors`)
    - `(auth)/` — auth pages (`/login`) with centered auth `layout.tsx`
    - `(participant)/` — `/participant/*` with participant portal `layout.tsx`
    - `(sponsor)/` — `/sponsor/*` with sponsor portal `layout.tsx`
    - `(oc)/` — `/oc/*` with OC console `layout.tsx`
    - `(admin)/` — `/admin/*` with root Admin console `layout.tsx`
- **SOLID & Modular Structure (`frontend/src/`)**:
  - Single responsibility per file/hook/component, Principle of Least Knowledge (components talk only to hooks/props, never directly to `apiClient` or internal cache keys), strict TypeScript (no `any`), zero duplicated UI shells/skeletons:
  - `app/` — lean RSC layouts & pages organized by route groups.
  - `components/ui/` — `shadcn/ui` primitives only.
  - `components/providers/` — client providers (`QueryProvider`).
  - `components/<domain>/` — modular domain components (`auth/`, `layout/`, `event/`, `teams/`, `projects/`, `sponsor/`, `admin/`, `showcase/`).
  - `hooks/queries/` & `hooks/mutations/` — TanStack Query hooks.
  - `lib/api/` — Axios instance, interceptors, CSRF manager, `ApiError`, and domain API modules.
  - `lib/query/` — centralized query key factory (`keys.ts`).
  - `types/api/` — TypeScript interfaces matching `docs/API.md` camelCase DTOs.

---

## Verification

### Backend (`cd backend`)

```bash
cd backend && \
cargo fmt --all -- --check && \
cargo clippy --workspace --all-targets --all-features -- -D warnings && \
cargo check --workspace --all-targets --all-features && \
cargo test --workspace --all-targets --all-features && \
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```

### Frontend (`cd frontend`)

```bash
cd frontend && npm run lint && npm run typecheck && npm run build
```

# 14 — Architecture and Acceptance Tests

## 1. Selected Rust Backend Stack

| Component | Technology |
|---|---|
| HTTP API | Axum + Tokio |
| ORM & Migrations | SeaORM + `sea-orm-migration` (PostgreSQL + Tokio runtime) |
| Validation & DTOs | Serde (`deny_unknown_fields`), `validator` / explicit domain validation |
| Middleware | `tower`, `tower-http` |
| Object Storage | AWS SDK for Rust (S3-compatible Cloudflare R2, images only) |
| Auth | OAuth2 / OIDC client, opaque PostgreSQL-backed sessions |
| API Docs | `utoipa` OpenAPI |
| Errors & Telemetry | `thiserror`, `tracing`, `tracing-subscriber` |
| Worker | Tokio + PostgreSQL durable queue |
| Testing | `cargo test`, `tower::ServiceExt`, isolated PostgreSQL integration DB + mock OIDC |

> [!IMPORTANT]
> Use one shared SeaORM `DatabaseConnection` pool per process. Do not add a separate SQLx data-access layer, Redis, Kafka, or microservices for MVP.

---

## 2. Cargo Workspace Layout

```text
backend/
├── Cargo.toml                 # workspace dependencies and lint policy
├── Cargo.lock
├── .env.example               # variable names only; never commit secrets
├── Dockerfile
├── compose.yaml               # local PostgreSQL and API/worker
├── crates/
│   ├── app/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── config.rs
│   │       ├── state.rs
│   │       ├── router.rs
│   │       ├── error.rs
│   │       ├── bin/
│   │       │   ├── api.rs
│   │       │   ├── worker.rs
│   │       │   └── bootstrap_admin.rs
│   │       ├── middleware/    # auth.rs, csrf.rs, request_id.rs
│   │       ├── common/        # pagination.rs, revision.rs, urls.rs, authorization.rs
│   │       ├── infrastructure/# database.rs, storage.rs, email.rs, jobs.rs
│   │       └── modules/       # auth, access, users, events, teams, projects, catalog,
│   │                          # media, sponsors, submissions, judging, oc, admin, showcase, audit
│   ├── entity/                # SeaORM entities, enums, relations
│   └── migration/             # Migrator and ordered migrations
└── tests/                     # PostgreSQL integration tests
```

Each feature module follows a clean layered layout: `mod.rs`, `routes.rs`, `handlers.rs`, `dto.rs`, `service.rs`, `repository.rs`, `validation.rs`, `tests.rs`.
- **Handlers** extract DTOs and call services (never access DB directly).
- **Services** own business invariants, resource authorization, and DB transaction boundaries.
- **Repositories** accept `&impl ConnectionTrait` or `&DatabaseTransaction` so multi-table writes share one transaction.
- **Error Mapping:** Centralized `AppError: IntoResponse` maps DB constraint violations to stable API error codes without leaking internal details.

---

## 3. Suggested Implementation Sequence

1. PostgreSQL migrations, event config, auth/allowlist, and role middleware.
2. Team lifecycle with concurrency tests; project draft and revision (`If-Match`) handling.
3. All submission fields, catalog, and independent sponsor applications.
4. R2 image upload sessions, worker validation, media attachment, and YouTube URL validation.
5. Review/submit, immutable snapshots, outbox, and deadline enforcement.
6. OC/admin management, sponsor staff assignments, sponsor portal, and exports.
7. Public showcase projections, pagination/search/filters, awards, and cache invalidation.
8. Security, integration tests, load tests, backups, and deployment readiness.

CI Checks: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.

---

## 4. Acceptance Test Matrix

| Scenario | Expected Result |
|---|---|
| Unallowlisted or unverified email | Access denied; no user, identity, session, or auth cookie created |
| Configured admin email absent from persisted allowlist | Denied |
| Seeded admin before event creation | Can sign in and configure event |
| OAuth callback state replay, nonce mismatch, or missing browser binding | Denied |
| Google subject matches but email changed | Denied pending recovery |
| Sponsor loses last assignment | Session revoked; next login denied |
| Restore revoked email | Old session remains revoked; fresh OAuth required |
| Concurrent first login and revocation | Serialized by access-row lock; no usable unauthorized session |
| Admin or OC appoints sponsor before login | Sponsor signs in with correct assignment |
| OC attempts to appoint `OC` | `403 Forbidden` |
| OC adds/imports/corrects/revokes/restores `PARTICIPANT` or `SPONSOR` allowlist in own event | Allowed and audited; immediately enforced |
| OC edits privileged allowlist entry or another event | `403 Forbidden` |
| Admin or OC corrects an already bound participant email | `409 Conflict` |
| Concurrent email correction and first OAuth login | Serialized by access-row lock; no identity reassignment |
| Revoked account with live cookie | Protected request denied immediately (`401`/`403`) |
| Participant attempts two concurrent team joins | Exactly one succeeds |
| Last team slot contested | Exactly one joins |
| Leader leaves with remaining members | Rejected (`409`); requires leadership transfer first |
| Removed member attempts project save or upload complete | Denied (`403`) |
| 101-character short description | Validation error (`422`) |
| Markdown containing `<script>` | Sanitized; no script executes |
| Exactly 3 tracks, project picks 2 | Rejected (`400`/`422`) |
| Gallery has 2 or 7 images | Final submission blocked (`422`) |
| Non-square logo | Rejected by worker |
| Non-16:9 cover/gallery | Accepted with recommendation |
| Participant sends `prizeIds` | Rejected as unknown field (`400`/`422`) |
| Sponsor assigns category belonging to another sponsor | Rejected (`422`) |
| Logo/cover reused as gallery or wrong asset kind | Rejected (`422`) |
| Non-blockchain project selects `usesBlockchain: false` | Valid |
| Sponsor A incomplete and Sponsor B complete | Finalization blocked until A is completed or removed |
| Rating missing, `0`, fractional, or `> 10` | Invalid (`422`) |
| Sponsor A reads Sponsor B application/feedback | Denied (`403`/`404`) |
| Sponsor A browses all eligible submitted projects (full project details) | Allowed; never includes participant emails or Sponsor B feedback |
| Invalid YouTube URL or missing video URL | Submission blocked (`422`) |
| Two editors use same revision | One succeeds; stale writer gets `409 Conflict` |
| Duplicate submit with same `Idempotency-Key` | Returns original confirmation; only one version created |
| Draft changed after successful submission | Previous submitted version preserved |
| Deadline crossed while waiting for project lock | Finalization denied (`403`) |
| Admin publishes latest valid version | Public card/detail available; private fields absent |
| Unpublished or disqualified project | Public `404`, excluded from pagination/facets |
| Public page with filters and 83 results at limit 24 | 4 pages; stable order, accurate totals |
| Feedback/rating export | Only authorized sponsor's data, CSV-injection safe |
| R2 cleanup attempts to delete historical asset | Prevented |
| Email delivery fails after finalization | Submission remains valid; job retries |

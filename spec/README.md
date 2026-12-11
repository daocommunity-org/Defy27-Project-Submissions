# Hackathon Platform — Backend Specification

**Version:** 3.1  
**Database:** PostgreSQL  
**API:** REST JSON (`/api/v1`)  
**Object Storage:** Cloudflare R2 (images only)  
**Backend Stack:** Rust / Axum / SeaORM / Tokio

---

## Overview

This specification defines an invite-only hackathon platform inspired by ETHGlobal, featuring participant teams, one project per team, three configurable event tracks, independent sponsor applications, direct-to-R2 image uploads, immutable versioned final submissions, organizer (OC) and administrator operations, and a public paginated showcase.

> [!NOTE]
> This is a proposed implementation specification, not a claim that ETHGlobal uses these internals.

### Core Architectural Decisions

- **Authentication:** OAuth-only sign-in (Google OpenID Connect initial provider) with verified email and **mandatory persisted allowlisting** for every authenticated role. No passwords, OTPs, magic links, or public registration.
- **Event Scoping:** The UI supports one active event at a time, while the database schema and API routes are event-scoped (`/api/v1/events/{eventId}/...`) to support future events.
- **Team Leadership:** Team leader is a per-team membership attribute (`team_members.role = LEADER`), never a fifth platform role.
- **Immutability & Concurrency:** Working drafts use optimistic concurrency (`ETag` / `If-Match` with monotonic `revision`). Finalizing a submission atomically creates an immutable snapshot (`submissions`) without destroying or overwriting prior versions when drafts are later edited.
- **Storage:** Images only in private Cloudflare R2 via short-lived presigned URLs and sandboxed worker validation. Demo videos are validated YouTube URLs only (no R2 video storage or transcoding in MVP).

---

## Specification Index

| Document | Scope |
|---|---|
| [01-roles-and-authorization.md](./01-roles-and-authorization.md) | Platform roles, team leader semantics, full permission matrix, admin bootstrap, and privilege boundaries. |
| [02-authentication-and-sessions.md](./02-authentication-and-sessions.md) | Google OIDC flow, PKCE/nonce/browser-binding, `__Host-hackathon_session` (`SameSite=Lax`), CSRF protection, profile & auth endpoints. |
| [03-allowlist-and-access-management.md](./03-allowlist-and-access-management.md) | Offline admin bootstrap, `event_access` lifecycle, bulk CSV/JSON import, unbound email edits, role changes, and revocations. |
| [04-data-model-and-schema.md](./04-data-model-and-schema.md) | Complete database specification (no raw SQL DDL): all enums, 35 tables, every column's type/defaults/constraints, indexes, and transactional invariants. |
| [05-teams-and-membership.md](./05-teams-and-membership.md) | Team creation, encrypted invite codes, capacity/deadline enforcement, leadership transfer, and Team API endpoints. |
| [06-project-drafts-and-validation.md](./06-project-drafts-and-validation.md) | Draft optimistic concurrency, all 7 form sections, Markdown/YouTube validation, and Project Draft & Catalog API endpoints. |
| [07-media-storage-and-uploads.md](./07-media-storage-and-uploads.md) | Private R2 bucket keys, CORS, single/multipart upload flows, worker magic-byte & dimension verification, and Upload/Asset API endpoints. |
| [08-submissions-lifecycle-and-versioning.md](./08-submissions-lifecycle-and-versioning.md) | Event phases, DB clock deadline checks, `Idempotency-Key` contract, immutable snapshots, disqualification, and outbox notifications. |
| [09-sponsor-portal-and-judging.md](./09-sponsor-portal-and-judging.md) | Sponsor dashboard gating, staff assignments, category assignment, scoring vs. product rating, analytics, CSV exports, and Sponsor API endpoints. |
| [10-oc-and-admin-operations.md](./10-oc-and-admin-operations.md) | Global event setup, OC vs. Admin boundaries, overrides, catalog/track/sponsor management, publications, awards, audit logs, and async exports. |
| [11-public-showcase-api.md](./11-public-showcase-api.md) | Isolated public showcase API, offset & keyset cursor pagination, full-text search, multi-facet filters, and cache invalidation. |
| [12-api-conventions-headers-and-errors.md](./12-api-conventions-headers-and-errors.md) | REST `/api/v1` conventions, full request/response header reference, cookie attributes, error JSON envelope, and pagination standards. |
| [13-security-concurrency-and-reliability.md](./13-security-concurrency-and-reliability.md) | Security controls, row-lock ordering, deadlock retries, PostgreSQL job queue (`SKIP LOCKED`), outbox, backups, health checks, and SLAs. |
| [14-architecture-and-acceptance-tests.md](./14-architecture-and-acceptance-tests.md) | Rust/Axum/SeaORM workspace layout, module boundaries, configuration, implementation sequence, and complete acceptance test matrix. |

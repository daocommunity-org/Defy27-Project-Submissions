# 04 — Data Model and Schema Specification

This document specifies the complete PostgreSQL logical data model, custom enum types, every table, every column's data type, nullability, default values, key/uniqueness rules, check constraints, indexes, and cross-row transactional invariants.

> [!NOTE]
> All UUID primary keys default to `gen_random_uuid()`. All timestamps use `timestamptz` stored in UTC. Case-insensitive text fields use PostgreSQL `citext`.

---

## 1. Custom Enum Types

| Enum Name | Allowed Values | Usage |
|---|---|---|
| `platform_role` | `PARTICIPANT`, `SPONSOR`, `OC`, `ADMIN` | Platform-level and event-level access roles |
| `team_role` | `LEADER`, `MEMBER` | Per-team membership role |
| `media_kind` | `LOGO`, `COVER`, `GALLERY` | Project image asset classification |
| `media_status` | `PENDING`, `UPLOADING`, `UPLOADED`, `PROCESSING`, `READY`, `FAILED`, `ABORTED` | Image upload and worker verification lifecycle |
| `tech_kind` | `MAIN`, `FRAMEWORK`, `OTHER` | Project technology tag category |
| `future_intent` | `YES`, `MAYBE`, `NO` | Post-hackathon continuation intent |
| `network_env` | `MAINNET`, `TESTNET`, `OTHER` | Blockchain deployment environment |

---

## 2. Identity, Auth & Access Tables

### 2.1 `users`
Global verified user accounts and profile metadata. Stores no passwords or OAuth tokens.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | System-generated user identifier |
| `email` | `citext` | No | — | Unique | Normalized verified email; private |
| `display_name` | `text` | No | — | Length 1–100 chars | Publicly projectable display name |
| `avatar_url` | `text` | Yes | `NULL` | — | Optional profile image URL |
| `github_url` | `text` | Yes | `NULL` | — | Optional GitHub profile URL |
| `linkedin_url` | `text` | Yes | `NULL` | — | Optional LinkedIn profile URL |
| `is_main_admin` | `boolean` | No | `false` | Partial Unique Index (`WHERE is_main_admin`) | Cached marker for singleton admin; never sufficient alone for auth |
| `disabled_at` | `timestamptz` | Yes | `NULL` | — | Account disabled timestamp; `NULL` = enabled |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `updated_at` | `timestamptz` | No | `now()` | — | Last mutation timestamp (UTC) |

### 2.2 `identities`
Stable OIDC provider subject binding to a local user account.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `issuer` | `text` | No | — | Composite PK (`issuer`, `subject`) | Verified OIDC issuer URL |
| `subject` | `text` | No | — | Composite PK (`issuer`, `subject`) | Stable provider `sub` claim (never email) |
| `user_id` | `uuid` | No | — | FK → `users.id` | Bound local user account |

### 2.3 `admin_login_allowlist`
Singleton persisted authorization for the main administrator, seeded offline.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `singleton` | `boolean` | No | `true` | Primary Key; `CHECK (singleton)` | Enforces at most one row globally |
| `email` | `citext` | No | — | Unique | Approved admin email; private |
| `user_id` | `uuid` | Yes | `NULL` | Unique; FK → `users.id` | Bound on first authorized admin login |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `revoked_at` | `timestamptz` | Yes | `NULL` | — | Revocation timestamp; `NULL` = active |

### 2.4 `oauth_login_attempts`
Short-lived, single-use OAuth correlation records.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Attempt identifier |
| `state_hash` | `bytea` | No | — | Unique | Hash of random OAuth `state` |
| `browser_binding_hash` | `bytea` | No | — | — | Hash of `__Host-oauth_bind` cookie secret |
| `nonce_hash` | `bytea` | No | — | — | Hash of OIDC `nonce` |
| `pkce_ciphertext` | `bytea` | No | — | — | AEAD-encrypted PKCE code verifier |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `expires_at` | `timestamptz` | No | — | `CHECK (expires_at > created_at)`; Indexed | Expiration timestamp |
| `consumed_at` | `timestamptz` | Yes | `NULL` | — | Atomically set when callback claims attempt |

### 2.5 `sessions`
Opaque server-side sessions bound to explicit access authorization.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Session identifier |
| `user_id` | `uuid` | No | — | FK → `users.id`; Indexed | Authenticated user |
| `token_hash` | `bytea` | No | — | Unique | SHA-256 hash of opaque session cookie token |
| `csrf_hash` | `bytea` | No | — | — | Hash of active session-bound CSRF token |
| `event_access_id` | `uuid` | Yes | `NULL` | FK → `event_access.id`; Partial Index (`WHERE revoked_at IS NULL`) | Event allowlist row (`NULL` for admin) |
| `admin_access` | `boolean` | Yes | `NULL` | FK → `admin_login_allowlist.singleton` | Admin allowlist marker (`NULL` for event roles) |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `expires_at` | `timestamptz` | No | — | Indexed | Absolute expiry (24h from creation) |
| `revoked_at` | `timestamptz` | Yes | `NULL` | — | Revocation timestamp; `NULL` = active |

*Table Constraint:* Exactly one of `event_access_id` or `admin_access` must be non-null (`num_nonnulls(event_access_id, admin_access) = 1`).

### 2.6 `event_access`
Event-scoped email allowlist and role appointments (may exist prior to first login).

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Access entry identifier |
| `event_id` | `uuid` | No | — | FK → `events.id`; Unique (`event_id`, `email`), Unique (`event_id`, `user_id`) | Owning event |
| `email` | `citext` | No | — | — | Normalized approved email |
| `role` | `platform_role` | No | — | `CHECK (role <> 'ADMIN')`; Partial Index (`event_id`, `role` `WHERE revoked_at IS NULL`) | `PARTICIPANT`, `SPONSOR`, or `OC` |
| `user_id` | `uuid` | Yes | `NULL` | FK → `users.id` | Bound on first authorized login |
| `appointed_by` | `uuid` | No | — | FK → `users.id` | Admin or OC who created entry |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `revoked_at` | `timestamptz` | Yes | `NULL` | — | Revocation timestamp; `NULL` = active |

---

## 3. Event & Track Tables

### 3.1 `events`
Event configuration, phase windows, and policy limits.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Event identifier |
| `slug` | `text` | No | — | Unique | URL-safe public slug |
| `name` | `text` | No | — | — | Display name |
| `timezone` | `text` | No | `'Asia/Kolkata'` | — | IANA display timezone |
| `rules_version` | `text` | No | — | — | Current rules version identifier |
| `rules_markdown` | `text` | No | — | — | Event rules in Markdown |
| `team_open` | `timestamptz` | No | — | — | Team formation window start (inclusive) |
| `team_deadline` | `timestamptz` | No | — | `team_open < team_deadline` | Team membership cutoff (exclusive) |
| `submission_open` | `timestamptz` | No | — | — | Submission window start (inclusive) |
| `submission_deadline` | `timestamptz` | No | — | `submission_open < submission_deadline`, `team_deadline <= submission_deadline` | Final submission cutoff (exclusive) |
| `review_release_at` | `timestamptz` | Yes | `NULL` | — | Earliest sponsor review release time |
| `showcase_release_at` | `timestamptz` | Yes | `NULL` | — | Earliest public showcase release time |
| `min_team_size` | `integer` | No | `1` | `> 0` | Minimum eligible team size |
| `max_team_size` | `integer` | No | — | `>= min_team_size` | Maximum eligible team size |
| `max_sponsors` | `integer` | Yes | `NULL` | `>= 0` | Optional cap on sponsor applications per project |
| `active` | `boolean` | No | `false` | Partial Unique Index (`WHERE active`) | At most one active event in UI |

### 3.2 `tracks`
Exactly three numbered track slots per active event.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`event_id`, `id`) | Track identifier |
| `event_id` | `uuid` | No | — | FK → `events.id` | Owning event |
| `slot` | `smallint` | No | — | `BETWEEN 1 AND 3`; Unique (`event_id`, `slot`) | Track slot ordinal (1–3) |
| `slug` | `text` | No | — | Unique (`event_id`, `slug`) | URL-safe track slug |
| `name` | `text` | No | — | — | Track name |
| `description` | `text` | No | — | — | Track summary |
| `icon_url` | `text` | Yes | `NULL` | — | Optional track icon URL |
| `problem_markdown` | `text` | Yes | `NULL` | — | Optional problem statement |
| `judging_markdown` | `text` | Yes | `NULL` | — | Optional judging criteria |
| `active` | `boolean` | No | `true` | — | Active status |

---

## 4. Team Tables

### 4.1 `teams`
Team identity and encrypted invite code.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`event_id`, `id`) | Team identifier |
| `event_id` | `uuid` | No | — | FK → `events.id` | Owning event |
| `name` | `text` | No | — | Length 3–50 chars | Team display name |
| `invite_digest` | `bytea` | No | — | Unique | HMAC digest for invite code lookup |
| `invite_ciphertext` | `bytea` | No | — | — | AEAD-encrypted code for authorized display |
| `created_by` | `uuid` | No | — | FK → `users.id` | Creator user |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `updated_at` | `timestamptz` | No | `now()` | — | Last mutation timestamp (UTC) |
| `archived_at` | `timestamptz` | Yes | `NULL` | — | Soft-archival timestamp; `NULL` = active |

### 4.2 `team_members`
Current team roster and leadership.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `event_id` | `uuid` | No | — | Composite FK (`event_id`, `team_id`) → `teams` | Owning event |
| `team_id` | `uuid` | No | — | Composite PK (`team_id`, `user_id`) | Team reference |
| `user_id` | `uuid` | No | — | Composite PK (`team_id`, `user_id`); Unique (`event_id`, `user_id`); FK → `users.id` | Member user (1 team per event) |
| `role` | `team_role` | No | — | Partial Unique Index (`team_id` `WHERE role = 'LEADER'`) | `LEADER` or `MEMBER` |
| `joined_at` | `timestamptz` | No | `now()` | — | Join timestamp (UTC) |

---

## 5. Project Draft & Catalog Tables

### 5.1 `projects`
Mutable working draft; one per team.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`event_id`, `id`) | Project identifier |
| `event_id` | `uuid` | No | — | FK → `events.id` | Owning event |
| `team_id` | `uuid` | No | — | Unique; Composite FK (`event_id`, `team_id`) → `teams` | Owning team |
| `track_id` | `uuid` | Yes | `NULL` | Composite FK (`event_id`, `track_id`) → `tracks` | Selected track |
| `slug` | `text` | No | — | Unique (`event_id`, `slug`) | Stable public slug |
| `name` | `text` | No | `''` | Length `<= 60` chars | Project name |
| `short_description` | `text` | No | `''` | Length `<= 100` chars; no `\r` or `\n` | Single-line summary |
| `description_md` | `text` | No | `''` | Length `<= 20,000` chars | Markdown description |
| `how_its_made_md` | `text` | No | `''` | Length `<= 20,000` chars | Technical Markdown |
| `source_code_url` | `text` | Yes | `NULL` | Length `<= 2,048` chars | Primary HTTPS repo URL |
| `live_demo_url` | `text` | Yes | `NULL` | Length `<= 2,048` chars | Optional HTTPS demo URL |
| `demo_video_url` | `text` | Yes | `NULL` | Length `<= 2,048` chars | Canonical YouTube watch URL |
| `uses_blockchain` | `boolean` | Yes | `NULL` | — | Explicit yes/no; `NULL` = unanswered |
| `continuation_intent` | `future_intent` | Yes | `NULL` | — | `YES` / `MAYBE` / `NO` |
| `future_plans` | `text` | Yes | `NULL` | Length `<= 2,000` chars | Private future plans text |
| `revision` | `bigint` | No | `0` | `>= 0` | Monotonic optimistic concurrency revision |
| `latest_submission_id` | `uuid` | Yes | `NULL` | Composite FK (`id`, `latest_submission_id`) → `submissions` | Latest valid submission |
| `disqualified_at` | `timestamptz` | Yes | `NULL` | — | Disqualification timestamp |
| `disqualification_reason` | `text` | Yes | `NULL` | — | Audited reason |
| `locked_at` | `timestamptz` | Yes | `NULL` | — | Explicit admin lock timestamp |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `updated_at` | `timestamptz` | No | `now()` | — | Last mutation timestamp (UTC) |

### 5.2 `chains`
Reusable blockchain network catalog.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Network identifier |
| `name` | `text` | No | — | Unique (`name`, `network_name`, `environment`) | Chain family name (e.g. Base) |
| `network_name` | `text` | No | — | Unique (`name`, `network_name`, `environment`) | Network label (e.g. Base Sepolia) |
| `environment` | `network_env` | No | — | Unique (`name`, `network_name`, `environment`) | `MAINNET`, `TESTNET`, or `OTHER` |
| `chain_identifier` | `text` | Yes | `NULL` | — | Optional chain ID (text) |
| `explorer_base_url` | `text` | Yes | `NULL` | — | Optional block explorer URL |
| `active` | `boolean` | No | `true` | — | Active status |

### 5.3 `project_deployments`
Selected or custom blockchain deployments on a project draft.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Deployment row ID |
| `project_id` | `uuid` | No | — | FK → `projects.id` | Owning project |
| `chain_id` | `uuid` | Yes | `NULL` | FK → `chains.id` | Catalog reference (`NULL` if custom) |
| `chain_name` | `text` | No | — | Unique (`project_id`, `chain_name`, `network_name`, `environment`) | Snapshot-safe chain name |
| `network_name` | `text` | No | — | Unique composite | Snapshot-safe network name |
| `environment` | `network_env` | No | — | Unique composite | `MAINNET`, `TESTNET`, or `OTHER` |
| `contract_address` | `text` | Yes | `NULL` | — | Optional deployed contract address |
| `explorer_url` | `text` | Yes | `NULL` | — | Optional HTTPS explorer proof URL |

### 5.4 `technologies`
Reusable categorized technology tag catalog.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Technology tag ID |
| `kind` | `tech_kind` | No | — | Unique (`kind`, `name`) | `MAIN`, `FRAMEWORK`, or `OTHER` |
| `name` | `citext` | No | — | Unique (`kind`, `name`) | Tag name |
| `active` | `boolean` | No | `true` | — | Active status |

### 5.5 `project_technologies`
Selected or custom technology labels on a project draft.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `project_id` | `uuid` | No | — | Composite PK (`project_id`, `kind`, `label`); FK → `projects.id` | Owning project |
| `kind` | `tech_kind` | No | — | Composite PK | `MAIN`, `FRAMEWORK`, or `OTHER` |
| `technology_id` | `uuid` | Yes | `NULL` | FK → `technologies.id` | Catalog reference (`NULL` if custom) |
| `label` | `citext` | No | — | Composite PK; Length 1–60 chars | Preserved label (deduped case-insensitively per kind) |

---

## 6. Media & Upload Tables

### 6.1 `media_assets`
Cloudflare R2 image upload metadata and worker-verified properties.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`project_id`, `id`) | Asset identifier |
| `project_id` | `uuid` | No | — | FK → `projects.id` | Owning project |
| `uploaded_by` | `uuid` | No | — | FK → `users.id` | Uploading user |
| `kind` | `media_kind` | No | — | — | `LOGO`, `COVER`, or `GALLERY` |
| `status` | `media_status` | No | `'PENDING'` | — | Lifecycle state |
| `original_key` | `text` | No | — | Unique | Private R2 staging key |
| `processed_key` | `text` | Yes | `NULL` | Unique | Private immutable normalized WebP key |
| `original_filename` | `text` | No | — | — | Client filename (display only) |
| `declared_mime` | `text` | No | — | — | Client-declared MIME (untrusted) |
| `verified_mime` | `text` | Yes | `NULL` | — | Worker-verified MIME |
| `declared_bytes` | `bigint` | No | — | `> 0` | Client-declared byte size |
| `actual_bytes` | `bigint` | Yes | `NULL` | — | Verified byte size |
| `width` | `integer` | Yes | `NULL` | — | Decoded width in pixels |
| `height` | `integer` | Yes | `NULL` | — | Decoded height in pixels |
| `checksum_sha256` | `text` | Yes | `NULL` | — | Verified hex SHA-256 checksum |
| `error_code` | `text` | Yes | `NULL` | — | Safe machine-readable failure code |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `ready_at` | `timestamptz` | Yes | `NULL` | — | Timestamp asset became `READY` |
| `deleted_at` | `timestamptz` | Yes | `NULL` | — | Soft-deletion timestamp |

### 6.2 `project_media`
Current ordered image attachments on a project draft.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `project_id` | `uuid` | No | — | Composite PK (`project_id`, `asset_id`); FK → `projects.id` | Owning project |
| `asset_id` | `uuid` | No | — | Composite PK; Composite FK (`project_id`, `asset_id`) → `media_assets` | Attached asset |
| `kind` | `media_kind` | No | — | Unique (`project_id`, `kind`, `position`) | `LOGO`, `COVER`, or `GALLERY` |
| `position` | `smallint` | No | `0` | `GALLERY`: `0..5`; `LOGO`/`COVER`: `0` | Zero-based display order |
| `caption` | `text` | Yes | `NULL` | — | Optional public caption |

### 6.3 `uploads`
Temporary upload session and multipart state (images only).

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Upload session ID |
| `asset_id` | `uuid` | No | — | Unique; FK → `media_assets.id` | Target asset |
| `multipart_id` | `text` | Yes | `NULL` | — | R2 multipart upload ID (private) |
| `state` | `text` | No | — | `IN ('OPEN', 'COMPLETING', 'COMPLETE', 'ABORTED', 'EXPIRED')` | Upload session state |
| `part_size` | `bigint` | Yes | `NULL` | — | Configured chunk size in bytes |
| `expires_at` | `timestamptz` | No | — | — | Session expiration timestamp |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |

### 6.4 `upload_parts`
Recorded multipart upload parts for verification.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `upload_id` | `uuid` | No | — | Composite PK (`upload_id`, `part_number`); FK → `uploads.id` | Parent upload session |
| `part_number` | `integer` | No | — | Composite PK; `BETWEEN 1 AND 10000` | 1-based part number |
| `etag` | `text` | No | — | — | R2-returned ETag |
| `size_bytes` | `bigint` | No | — | `> 0` | Part byte size |

---

## 7. Sponsor & Judging Tables

### 7.1 `sponsors`
Event sponsor catalog and judging policy.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`event_id`, `id`) | Sponsor identifier |
| `event_id` | `uuid` | No | — | FK → `events.id` | Owning event |
| `slug` | `text` | No | — | Unique (`event_id`, `slug`) | URL-safe sponsor slug |
| `name` | `text` | No | — | — | Sponsor display name |
| `logo_url` | `text` | Yes | `NULL` | — | Branding logo URL |
| `description_md` | `text` | No | — | — | Markdown description |
| `website_url` | `text` | Yes | `NULL` | — | Sponsor website |
| `docs_url` | `text` | Yes | `NULL` | — | Sponsor developer docs URL |
| `allow_multiple_prizes` | `boolean` | No | `true` | — | Whether staff may assign multiple prize categories |
| `active` | `boolean` | No | `true` | — | Active status |
| `display_order` | `integer` | No | `0` | — | UI sort order |

### 7.2 `sponsor_staff`
Assigns an allowlisted `SPONSOR` account to a sponsor organization.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `event_id` | `uuid` | No | — | Composite FK (`event_id`, `sponsor_id`) → `sponsors` | Owning event |
| `sponsor_id` | `uuid` | No | — | Composite PK (`sponsor_id`, `access_id`) | Sponsor organization |
| `access_id` | `uuid` | No | — | Composite PK; FK → `event_access.id` | Allowlisted sponsor user |
| `appointed_by` | `uuid` | No | — | FK → `users.id` | Admin who assigned staff |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |

### 7.3 `sponsor_prizes`
Sponsor-defined prize categories (assigned by sponsor staff during judging, never by participants).

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`sponsor_id`, `id`) | Prize category ID |
| `sponsor_id` | `uuid` | No | — | FK → `sponsors.id` | Owning sponsor |
| `title` | `text` | No | — | — | Prize title |
| `description_md` | `text` | No | — | — | Markdown description |
| `eligibility_md` | `text` | Yes | `NULL` | — | Optional eligibility criteria |
| `criteria_md` | `text` | Yes | `NULL` | — | Optional scoring criteria |
| `amount_minor` | `bigint` | Yes | `NULL` | `>= 0` | Prize amount in minor currency units |
| `currency` | `char(3)` | Yes | `NULL` | — | ISO-4217 currency code |
| `active` | `boolean` | No | `true` | — | Active status |

### 7.4 `sponsor_applications`
Mutable participant draft application to one sponsor.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`id`, `sponsor_id`) | Draft application ID |
| `event_id` | `uuid` | No | — | Composite FK (`event_id`, `project_id`) → `projects`; (`event_id`, `sponsor_id`) → `sponsors` | Owning event |
| `project_id` | `uuid` | No | — | Unique (`project_id`, `sponsor_id`) | Owning project |
| `sponsor_id` | `uuid` | No | — | Unique (`project_id`, `sponsor_id`) | Target sponsor |
| `justification_md` | `text` | No | `''` | Length `<= 10,000` chars | Private integration justification |
| `feedback` | `text` | No | `''` | Length `<= 5,000` chars | Private product/DX feedback |
| `product_rating` | `smallint` | Yes | `NULL` | `BETWEEN 1 AND 10` | Explicit 1–10 rating (`NULL` in draft only) |

### 7.5 `application_source_links`
Integration source URLs for a draft sponsor application.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `application_id` | `uuid` | No | — | Composite PK (`application_id`, `url`); FK → `sponsor_applications.id` (`ON DELETE CASCADE`) | Parent draft application |
| `url` | `text` | No | — | Composite PK | HTTPS URL to relevant code/commit |

### 7.6 `submitted_applications`
Immutable private sponsor application projection created on finalization.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`id`, `sponsor_id`) | Submitted application ID |
| `submission_id` | `uuid` | No | — | Unique (`submission_id`, `sponsor_id`); FK → `submissions.id` | Parent immutable submission |
| `sponsor_id` | `uuid` | No | — | FK → `sponsors.id`; Indexed (`sponsor_id`, `submission_id`) | Target sponsor |
| `justification_md` | `text` | No | — | — | Frozen justification |
| `source_links` | `text[]` | No | — | — | Frozen array of HTTPS source URLs |
| `feedback` | `text` | No | — | — | Frozen private feedback |
| `product_rating` | `smallint` | No | — | `BETWEEN 1 AND 10` | Frozen 1–10 product rating |

### 7.7 `sponsor_category_assignments`
Prize categories assigned to a submitted application by sponsor staff (or admin override).

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `application_id` | `uuid` | No | — | Composite PK (`application_id`, `prize_id`); Composite FK (`application_id`, `sponsor_id`) → `submitted_applications` | Target submitted application |
| `sponsor_id` | `uuid` | No | — | Composite FK (`sponsor_id`, `prize_id`) → `sponsor_prizes` | Owning sponsor |
| `prize_id` | `uuid` | No | — | Composite PK | Assigned prize category |
| `assigned_by` | `uuid` | No | — | FK → `users.id` | Assigning staff or admin |
| `assigned_at` | `timestamptz` | No | `now()` | — | Assignment timestamp (UTC) |

### 7.8 `sponsor_reviews`
Reviewer-specific judging scores and notes per assigned category.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Review identifier |
| `application_id` | `uuid` | No | — | FK → `submitted_applications.id`; Composite FK (`application_id`, `prize_id`) → `sponsor_category_assignments` | Target submitted application |
| `reviewer_id` | `uuid` | No | — | FK → `users.id`; Unique (`application_id`, `reviewer_id`, `prize_id`) | Reviewer user |
| `prize_id` | `uuid` | No | — | FK → `sponsor_prizes.id` | Assigned prize category |
| `score` | `numeric(5,2)` | No | — | `BETWEEN 0 AND 100` | Judging score (independent of `product_rating`) |
| `notes` | `text` | Yes | `NULL` | — | Private reviewer notes |
| `updated_at` | `timestamptz` | No | `now()` | — | Last update timestamp (UTC) |

---

## 8. Submission, Publication & Award Tables

### 8.1 `submissions`
Immutable final project versions. Runtime DB role has no `UPDATE`/`DELETE` grants.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key; Unique (`project_id`, `id`) | Submission version ID |
| `project_id` | `uuid` | No | — | FK → `projects.id`; Unique (`project_id`, `version`) | Owning project |
| `version` | `integer` | No | — | `> 0` | 1-based sequential version per project |
| `source_revision` | `bigint` | No | — | — | Draft `revision` captured |
| `snapshot` | `jsonb` | No | — | — | Versioned immutable JSONB of project & roster |
| `submitted_by` | `uuid` | No | — | FK → `users.id` | Submitting team leader |
| `submitted_at` | `timestamptz` | No | `now()` | — | Authoritative DB submission timestamp |
| `rules_version` | `text` | No | — | — | Rules version accepted |
| `publication_consent` | `boolean` | No | — | `CHECK (publication_consent)` (must be `true`) | Explicit consent to publish public fields |
| `confirmation_code` | `text` | No | — | Unique | Non-secret receipt code (e.g. `SUB-2026-AB12CD`) |

### 8.2 `submission_assets`
Immutable version-to-asset references to protect historical assets from cleanup.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `project_id` | `uuid` | No | — | Composite FK (`project_id`, `submission_id`) → `submissions`; (`project_id`, `asset_id`) → `media_assets` | Owning project |
| `submission_id` | `uuid` | No | — | Composite PK (`submission_id`, `asset_id`) | Immutable submission |
| `asset_id` | `uuid` | No | — | Composite PK | Referenced image asset |

### 8.3 `publications`
Sanitized public showcase projection and full-text search index.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `project_id` | `uuid` | No | — | Primary Key; Composite FK (`project_id`, `submission_id`) → `submissions`; (`event_id`, `project_id`) → `projects` | Published project |
| `submission_id` | `uuid` | No | — | — | Published submission version |
| `event_id` | `uuid` | No | — | Unique (`event_id`, `slug`); Partial Index (`event_id`, `published_at DESC`, `project_id DESC` `WHERE unpublished_at IS NULL`) | Owning event |
| `slug` | `text` | No | — | Unique (`event_id`, `slug`) | Public URL slug |
| `public_data` | `jsonb` | No | — | GIN Index (`jsonb_path_ops`) | Sanitized allowlisted public JSONB |
| `published_at` | `timestamptz` | No | `now()` | — | Publication timestamp |
| `unpublished_at` | `timestamptz` | Yes | `NULL` | — | Withdrawal timestamp |
| `search_document` | `tsvector` | No | — | GIN Index | Full-text search vector over public fields |

### 8.4 `awards`
Track and sponsor prize awards.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Award identifier |
| `project_id` | `uuid` | No | — | FK → `projects.id`; Composite FK (`project_id`, `submission_id`) → `submissions` | Awarded project |
| `submission_id` | `uuid` | No | — | — | Awarded submission version |
| `track_id` | `uuid` | Yes | `NULL` | FK → `tracks.id` | Awarded track (`NULL` if sponsor prize) |
| `prize_id` | `uuid` | Yes | `NULL` | FK → `sponsor_prizes.id` | Awarded sponsor prize (`NULL` if track award) |
| `title` | `text` | No | — | — | Award display title |
| `rank` | `integer` | Yes | `NULL` | `> 0` | Optional positive placement |
| `published_at` | `timestamptz` | Yes | `NULL` | — | Public release timestamp (`NULL` = unpublished) |

*Table Constraint:* Exactly one of `track_id` or `prize_id` must be non-null (`num_nonnulls(track_id, prize_id) = 1`).

---

## 9. Infrastructure, Idempotency & Audit Tables

### 9.1 `idempotency_keys`
Retry protection for mutating endpoints (e.g. `POST /submit`).

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `user_id` | `uuid` | No | — | Composite PK (`user_id`, `scope`, `key`); FK → `users.id` | Requesting user |
| `scope` | `text` | No | — | Composite PK | Operation + resource scope |
| `key` | `text` | No | — | Composite PK | Client-supplied `Idempotency-Key` |
| `request_hash` | `bytea` | No | — | — | Canonical request payload hash |
| `response_status` | `integer` | Yes | `NULL` | — | Stored HTTP status code |
| `response_body` | `jsonb` | Yes | `NULL` | — | Stored safe JSON response |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |
| `expires_at` | `timestamptz` | No | — | — | Expiration timestamp |

### 9.2 `audit_logs`
Append-only administrative and security audit trail.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `bigint` | No | Identity (`GENERATED ALWAYS`) | Primary Key; Indexed (`event_id`, `created_at DESC`, `id DESC`) | Monotonic audit sequence |
| `event_id` | `uuid` | Yes | `NULL` | FK → `events.id` | Event scope (`NULL` for global ops) |
| `actor_id` | `uuid` | Yes | `NULL` | FK → `users.id` | Acting user (`NULL` for system) |
| `action` | `text` | No | — | — | Stable operation name |
| `target_type` | `text` | No | — | — | Audited resource type |
| `target_id` | `uuid` | Yes | `NULL` | — | Audited resource UUID |
| `reason` | `text` | Yes | `NULL` | — | Operator-supplied reason |
| `metadata` | `jsonb` | No | `'{}'` | — | Redacted structured details (no secrets) |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |

### 9.3 `jobs`
Durable PostgreSQL background job queue with lease fencing.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Job identifier |
| `kind` | `text` | No | — | — | Job type identifier |
| `payload` | `jsonb` | No | — | — | Versioned job payload |
| `dedupe_key` | `text` | Yes | `NULL` | Unique | Optional deduplication key |
| `state` | `text` | No | `'PENDING'` | `IN ('PENDING', 'RUNNING', 'DONE', 'DEAD')`; Partial Index (`run_after`, `id` `WHERE state = 'PENDING'`) | Queue state |
| `attempts` | `integer` | No | `0` | — | Attempt counter |
| `run_after` | `timestamptz` | No | `now()` | — | Earliest execution time |
| `lease_until` | `timestamptz` | Yes | `NULL` | — | Worker lease expiration |
| `lease_token` | `uuid` | Yes | `NULL` | — | Fencing token for current worker |
| `last_error` | `text` | Yes | `NULL` | — | Redacted last error |
| `created_at` | `timestamptz` | No | `now()` | — | Creation timestamp (UTC) |

### 9.4 `outbox`
Transactional outbox for reliable email and async event dispatch.

| Field | Data Type | Nullable | Default | Constraints / Rules | Description |
|---|---|---|---|---|---|
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key | Outbox record ID |
| `event_type` | `text` | No | — | — | Domain event type |
| `payload` | `jsonb` | No | — | — | Event payload |
| `dedupe_key` | `text` | No | — | Unique | Deduplication key |
| `created_at` | `timestamptz` | No | `now()` | Partial Index (`created_at` `WHERE dispatched_at IS NULL`) | Creation timestamp (UTC) |
| `dispatched_at` | `timestamptz` | Yes | `NULL` | — | Dispatch timestamp |

---

## 10. Required Transactional Invariants (Beyond Constraints)

1. **OAuth & Session Binding:** Attempts are atomically consumed; access and account checks run under row locks before session issuance. Admin singleton must be active and bound to the same user; `users.is_main_admin` alone never authorizes.
2. **Event & Track Activation:** Exactly 3 active track slots (1–3) must exist before an event can be activated. Track/prize definitions freeze once submissions open (or require audited migration). Referenced catalog items are deactivated, never deleted.
3. **Team Leadership:** Every non-archived, non-empty team has **exactly one** `LEADER` (partial unique index enforces ≤ 1; service transactions enforce ≥ 1). Capacity and `team_deadline` are checked under lock; `UNIQUE(event_id, user_id)` prevents concurrent double-join.
4. **Sponsor & Award Integrity:** `sponsor_staff` must share `event_id` and `PARTICIPANT`/`SPONSOR` role consistency (`role = SPONSOR`, active allowlist). `sponsor_reviews` require an active `sponsor_category_assignments` row. Categories with existing reviews or awards cannot be removed without an audited admin operation.
5. **Media Attachment:** `project_media.kind` must match `media_assets.kind` and `status = READY`, with `deleted_at IS NULL`. Gallery positions must be contiguous (`0..N-1`) at finalization.
6. **Optimistic Concurrency & Immutable Snapshots:** All child-table draft edits lock `projects` (`FOR UPDATE`) and increment `revision` in the same transaction. `POST /submit` locks the same `projects` row, inserts `submissions`, `submitted_applications`, and `submission_assets` atomically, and updates `latest_submission_id`.
7. **Sanitized Publications:** `publications` stores a strictly allowlisted public projection, never raw `snapshot` data. Disqualification unpublishes or blocks publication.
8. **Soft Deletion & Retention:** Never hard-delete users, allowlist entries, or assets referenced by historical submissions.

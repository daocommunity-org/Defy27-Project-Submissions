# Migrations (`src/migrations/`)

SeaORM database migrations for `project_submission` using `sea-orm-migration` with plain `.sql` files loaded via `include_str!`.

## Files & Execution

- [`mod.rs`](./mod.rs) — Exposes `pub struct Migrator` implementing `MigratorTrait::migrations()`.
- [`m20261213_000001_create_auth_tables.rs`](./m20261213_000001_create_auth_tables.rs) — Runs [`sql/0001_auth_tables.up.sql`](./sql/0001_auth_tables.up.sql) on `up` and [`sql/0001_auth_tables.down.sql`](./sql/0001_auth_tables.down.sql) on `down`.
- [`m20261226_000002_rbac_audit_sponsors.rs`](./m20261226_000002_rbac_audit_sponsors.rs) — Runs [`sql/0002_rbac_audit_sponsors.up.sql`](./sql/0002_rbac_audit_sponsors.up.sql) on `up` and [`sql/0002_rbac_audit_sponsors.down.sql`](./sql/0002_rbac_audit_sponsors.down.sql) on `down`.
- **Startup Execution**: `src/main.rs` calls `Migrator::up(&db, None).await` immediately after `connect_db(&config.database_url).await`.

---

## Migration 1: `m20261213_000001_create_auth_tables`

### Enum

- **`platform_role`**: `PARTICIPANT | SPONSOR | OC | ADMIN`

---

### Tables Created (in dependency order)

#### 1. `users`
Stores verified user accounts and profile metadata (no passwords or OAuth tokens).

| Column | Type | Nullable | Default | Constraints / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key |
| `email` | `text` | No | — | Case-insensitive unique via `idx_users_email_lower` (`lower(email)`) |
| `display_name` | `text` | No | — | `CHECK (char_length(display_name) BETWEEN 1 AND 100)` |
| `avatar_url` | `text` | Yes | `NULL` | Profile image URL (e.g. from Google `picture`) |
| `github_url` | `text` | Yes | `NULL` | Optional GitHub profile URL |
| `linkedin_url` | `text` | Yes | `NULL` | Optional LinkedIn profile URL |
| `disabled_at` | `timestamptz` | Yes | `NULL` | Account disable timestamp (`NULL` = active) |
| `created_at` | `timestamptz` | No | `now()` | Creation timestamp (UTC) |
| `updated_at` | `timestamptz` | No | `now()` | Last update timestamp (UTC) |

---

#### 2. `identities`
Maps an OIDC provider identity `(issuer, subject)` to `users.id`.

| Column | Type | Nullable | Default | Constraints / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `issuer` | `text` | No | — | Composite PK `(issuer, subject)` |
| `subject` | `text` | No | — | Composite PK `(issuer, subject)` (Google `sub` claim) |
| `user_id` | `uuid` | No | — | FK -> `users(id)` |

---

#### 3. `event_settings`
Singleton configuration row for this hackathon edition (replaces multi-event `events` + `event_id` foreign keys).

| Column | Type | Nullable | Default | Constraints / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `singleton` | `boolean` | No | `true` | Primary Key; `CHECK (singleton)` enforces at most 1 row |
| `name` | `text` | No | — | Event display name |
| `timezone` | `text` | No | `'Asia/Kolkata'` | IANA display timezone |
| `rules_version` | `text` | No | — | Current rules version identifier |
| `rules_markdown` | `text` | No | — | Event rules in Markdown |
| `start_at` | `timestamptz` | No | — | Event start time (inclusive); teams can form, edit, and submit |
| `end_at` | `timestamptz` | No | — | Event end deadline (exclusive); `CHECK (start_at < end_at)` |
| `showcase_release_at` | `timestamptz` | Yes | `NULL` | Optional timestamp when public showcase opens |
| `min_team_size` | `integer` | No | `1` | `CHECK (min_team_size > 0)` |
| `max_team_size` | `integer` | No | — | `CHECK (max_team_size >= min_team_size)` |

---

#### 4. `admin_login_allowlist`
Singleton persisted allowlist for the platform `ADMIN`, seeded offline.

| Column | Type | Nullable | Default | Constraints / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `singleton` | `boolean` | No | `true` | Primary Key; `CHECK (singleton)` enforces at most 1 row |
| `email` | `text` | No | — | Case-insensitive unique via `idx_admin_allowlist_email_lower` |
| `user_id` | `uuid` | Yes | `NULL` | `UNIQUE` FK -> `users(id)`; bound on first authorized login |
| `created_at` | `timestamptz` | No | `now()` | Creation timestamp (UTC) |
| `revoked_at` | `timestamptz` | Yes | `NULL` | Revocation timestamp (`NULL` = active) |

---

#### 5. `allowlist`
Single-event email allowlist and role assignment for `PARTICIPANT`, `SPONSOR`, and `OC`.

| Column | Type | Nullable | Default | Constraints / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key |
| `email` | `text` | No | — | Case-insensitive unique via `idx_allowlist_email_lower` |
| `role` | `platform_role` | No | — | `CHECK (role <> 'ADMIN')` |
| `user_id` | `uuid` | Yes | `NULL` | `UNIQUE` FK -> `users(id)`; bound on first login |
| `appointed_by` | `uuid` | No | — | FK -> `users(id)` (`ADMIN` or `OC` who added the entry) |
| `created_at` | `timestamptz` | No | `now()` | Creation timestamp (UTC) |
| `revoked_at` | `timestamptz` | Yes | `NULL` | Revocation timestamp (`NULL` = active) |

- **Index**: `idx_allowlist_active_role` on `(role) WHERE revoked_at IS NULL`.

---

#### 6. `oauth_login_attempts`
Short-lived, single-use OAuth 2.0 / OIDC correlation records.

| Column | Type | Nullable | Default | Constraints / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key |
| `state_hash` | `bytea` | No | — | `UNIQUE` hash of OAuth `state` |
| `browser_binding_hash` | `bytea` | No | — | Hash of `__Host-oauth_bind` cookie secret |
| `nonce_hash` | `bytea` | No | — | Hash of OIDC `nonce` |
| `pkce_ciphertext` | `bytea` | No | — | Encrypted PKCE code verifier |
| `created_at` | `timestamptz` | No | `now()` | Creation timestamp (UTC) |
| `expires_at` | `timestamptz` | No | — | `CHECK (expires_at > created_at)`; indexed (`idx_oauth_login_attempts_expires_at`) |
| `consumed_at` | `timestamptz` | Yes | `NULL` | Set atomically on callback to prevent replay |

---

#### 7. `sessions`
Opaque server-side sessions bound to either an `allowlist` row or `admin_login_allowlist`.

| Column | Type | Nullable | Default | Constraints / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `uuid` | No | `gen_random_uuid()` | Primary Key |
| `user_id` | `uuid` | No | — | FK -> `users(id)`; indexed (`idx_sessions_user_id`) |
| `token_hash` | `bytea` | No | — | `UNIQUE` SHA-256 hash of opaque session cookie token |
| `csrf_hash` | `bytea` | No | — | Hash of session-bound CSRF token |
| `allowlist_id` | `uuid` | Yes | `NULL` | FK -> `allowlist(id)` (`NULL` for `ADMIN`) |
| `admin_access` | `boolean` | Yes | `NULL` | FK -> `admin_login_allowlist(singleton)` (`NULL` for non-admin roles) |
| `created_at` | `timestamptz` | No | `now()` | Creation timestamp (UTC) |
| `expires_at` | `timestamptz` | No | — | Absolute expiry timestamp; indexed (`idx_sessions_expires_at`) |
| `revoked_at` | `timestamptz` | Yes | `NULL` | Revocation timestamp (`NULL` = active) |

- **Table Constraint**: `CHECK (num_nonnulls(allowlist_id, admin_access) = 1)`
- **Partial Index**: `idx_sessions_active_allowlist` on `(allowlist_id) WHERE revoked_at IS NULL`

---

### Rollback (`down`)

Runs `sql/0001_auth_tables.down.sql` to drop all 7 tables in reverse dependency order and `platform_role`.

---

## Migration 2: `m20261226_000002_rbac_audit_sponsors`

Adds standard audit columns (`created_at`, `created_by`, `updated_at`, `updated_by`), simplified sponsor organizations, direct `allowlist.sponsor_id` linkage, and the append-only `audit_logs` table.

- **Altered tables**:
  - `users`: adds `created_by`, `updated_by` (nullable FK -> `users(id)` for self-OAuth/system creation).
  - `event_settings`: adds `created_at`, `created_by`, `updated_at`, `updated_by`.
  - `admin_login_allowlist`: adds `created_by`, `updated_at`, `updated_by`.
  - `allowlist`: renames `appointed_by` -> `created_by`; adds `updated_at`, `updated_by`, and `sponsor_id` (FK -> `sponsors(id)`).
  - Enforces `chk_allowlist_sponsor_role`: `(role = 'SPONSOR' AND sponsor_id IS NOT NULL) OR (role <> 'SPONSOR' AND sponsor_id IS NULL)`.
- **New table `sponsors`**:
  - `id` (`uuid` PK), `name` (`text`, 1..=120 trimmed, unique `lower(trim(name))`), `logo_url` (`text NULL`), `description` (`text NULL`, <= 2000), `website_url` (`text NULL`), `created_at`, `created_by` (NOT NULL FK -> `users(id)`), `updated_at`, `updated_by` (nullable FK -> `users(id)`).
- **New table `audit_logs`** (append-only):
  - `id` (`bigint GENERATED ALWAYS AS IDENTITY` PK), `actor_id` (`uuid NULL` FK -> `users(id)`), `action`, `target_type`, `target_id` (`uuid NULL`), `reason` (`text NULL`), `metadata` (`jsonb DEFAULT '{}'`), `created_at`.

---

## Migration 3: `m20261226_000003_event_settings_constraints`

Tightens constraints on the singleton `event_settings` table.

- **Backfill & `NOT NULL`**: Sets `showcase_release_at = end_at` where `NULL` (non-reversible on `down`), then sets `showcase_release_at NOT NULL`.
- **Chronological check**: `chk_event_settings_showcase_after_end` (`showcase_release_at >= end_at`). Legacy rows violating the new checks intentionally fail migration loudly.
- **Team-size defaults & cap**: `min_team_size DEFAULT 4`, `max_team_size DEFAULT 6`, `chk_event_settings_max_team_size_cap` (`max_team_size <= 20`).
- **String length checks**: `name` (`1..=120` trimmed), `timezone` (`1..=64` trimmed), `rules_version` (`1..=40` trimmed), `rules_markdown` (`<= 50000`).

---

## Migration 4: `m20261228_000004_create_teams_tables`

Creates `teams` and `team_members` with standard audit columns.

- **`teams`**: `id` (`uuid` PK), `name` (`1..=80` trimmed, unique `lower(trim(name))`), `join_code` (`8..=32`, unique), `leader_id` (FK -> `users(id)`), `created_at`, `created_by`, `updated_at`, `updated_by`.
- **`team_members`**: composite PK `(team_id, user_id)` with `ON DELETE CASCADE` on `team_id`, global `UNIQUE (user_id)` enforcing 1 team per participant, `joined_at`, `created_at`, `created_by`, `updated_at`, `updated_by`.

---

## Migration 5: `m20261228_000005_create_tracks_and_prizes`

Creates `track_kind` enum (`MAIN`, `SPONSOR`), `tracks`, and `track_prizes` with standard audit columns.

- **`tracks`**: `id` (`uuid` PK), `name` (`1..=120` trimmed, unique `lower(trim(name))`), `kind` (`track_kind`), `sponsor_id` (nullable FK -> `sponsors(id)`), `description` (`<= 2000`), `display_order` (`0..=10000`), `chk_tracks_kind_sponsor` (`MAIN` -> `sponsor_id IS NULL`, `SPONSOR` -> `sponsor_id IS NOT NULL`), and audit columns.
- **`track_prizes`**: `id` (`uuid` PK), `track_id` (FK -> `tracks(id) ON DELETE CASCADE`), `prize_name` (`1..=120` trimmed, unique per track `lower(trim(prize_name))`), `prize` (`1..=200` trimmed reward string such as `"$5,000"` or `"$2,000 Cloud Credits"`), `description` (`<= 1000`), `display_order` (`0..=10000`), and audit columns.

---

## Migration 6: `m20261228_000006_create_projects_tables`

Creates `project_status` (`DRAFT`, `SUBMITTED`, `DISQUALIFIED`), `deployment_network` (`MAINNET`, `TESTNET`, `LOCALNET`), `projects`, and `project_sponsor_applications` with standard audit columns.

- **`projects`**: `id` (`uuid` PK), `team_id` (`UNIQUE` FK -> `teams(id) ON DELETE CASCADE`), `slug` (unique `lower(slug)`), `status`, `revision` (optimistic concurrency lock), Steps 1–4 fields (`name`, `tagline`, `description`, `how_its_made`, `main_track_id`, URLs, `gallery_images` JSONB, `demo_video_url`, 6-bucket `tech_stack` JSONB, `chains` JSONB, `deployments` JSONB), lifecycle columns (`submitted_at`, `disqualified_at`, `disqualification_reason`), and audit columns.
- **`project_sponsor_applications`**: `id` (`uuid` PK), `project_id` (FK -> `projects(id) ON DELETE CASCADE`), `track_id` (FK -> `tracks(id) ON DELETE CASCADE`), `UNIQUE (project_id, track_id)`, `integration_explanation`, `code_reference_urls` JSONB, `feedback_rating` (`1..=10`), `feedback_comment`, and audit columns.

---

## Migration 7: `m20261228_000007_create_project_awards`

Creates the `project_awards` join table linking `SUBMITTED` projects to awarded `track_prizes` rows with standard audit columns.

- **`project_awards`**: `id` (`uuid` PK), `project_id` (FK -> `projects(id) ON DELETE CASCADE`), `prize_id` (FK -> `track_prizes(id) ON DELETE CASCADE`), `UNIQUE (project_id, prize_id)`, indexes on `project_id` and `prize_id`, and audit columns (`created_at`, `created_by NOT NULL`, `updated_at`, `updated_by NULL`).

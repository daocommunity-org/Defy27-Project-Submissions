# 13 — Security, Concurrency and Reliability

## 1. Security Controls

### 1.1 Transport, Cookies & Headers
- **TLS Everywhere:** HTTPS enforced in production; `__Host-` cookie prefix guarantees `Secure`, `Path=/`, and no `Domain` attribute.
- **SameSite=Lax + CSRF + Origin:** `SameSite=Lax` protects cookies on cross-site subrequests while allowing OIDC top-level redirects; unsafe cookie-authenticated requests additionally require `X-CSRF-Token` (verified against `sessions.csrf_hash`) and trusted `Origin`.
- **Strict CORS & CSP:** CORS restricted to exact frontend origins; Content Security Policy (CSP) blocks inline scripts and untrusted frames.

### 1.2 Input, Rendering & SSRF Defenses
- **Parameterized SQL:** SeaORM parameterized queries everywhere; bound parameters only for raw PostgreSQL features (`FOR UPDATE`, `SKIP LOCKED`, `tsvector`).
- **Markdown XSS Prevention:** Raw Markdown stored; rendered HTML passes through an allowlist sanitizer (no `<script>`, `<iframe>`, raw HTML, `javascript:` URIs, or unsanitized SVG).
- **URL & SSRF Safety:** Scalar URLs (`sourceCodeUrl`, `liveDemoUrl`, `demoVideoUrl`, `explorerUrl`) validate `https://` scheme and length (`<= 2,048`). Server **never** fetches arbitrary user-supplied URLs.
- **CSV Formula Injection:** Exported cells starting with `=`, `+`, `-`, `@`, `\t`, or `\r` are escaped.
- **Redacted Logging:** Logs include `X-Request-Id` and structured fields, never session tokens, CSRF tokens, OAuth codes, invite codes, or private sponsor feedback.

### 1.3 Rate Limiting & Storage Isolation
- **Rate Limits:** Applied per IP/account on `/auth/google/start`, `/auth/google/callback`, `POST /teams/join`, and `POST /uploads`.
- **R2 Least Privilege:** Server-only credentials scoped to bucket/actions; private bucket for all drafts; sandboxed image decoding with CPU/memory/time caps.

---

## 2. Concurrency & Locking Discipline

### 2.1 Global Lock Ordering
To prevent deadlocks across concurrent transactions (finalization, team join/leave, revocation, draft edits), all transactions acquire row locks (`FOR UPDATE`) in strict hierarchical order:
1. `event_access` / `admin_login_allowlist`
2. `events`
3. `teams` / `team_members`
4. `projects`
5. `media_assets` / `uploads`

### 2.2 Transaction Rules
- **No Network I/O in Transactions:** Never hold a PostgreSQL transaction open across Google OIDC, Cloudflare R2, or email provider network calls.
- **Retry Policy:** Transient PostgreSQL serialization (`40001`) and deadlock (`40P01`) errors are retried with bounded exponential backoff.
- **Clock Consistency:** Deadlines (`team_deadline`, `submission_deadline`) are rechecked using the PostgreSQL `now()` clock **after** acquiring locks.

---

## 3. Background Jobs & Transactional Outbox

### 3.1 Durable Job Queue (`jobs`)
- **Claiming:** Workers poll due `PENDING` jobs using `FOR UPDATE SKIP LOCKED`, setting `state = 'RUNNING'`, `lease_until`, and a unique `lease_token` (committed before external I/O).
- **Fencing:** Completion/failure updates succeed **only** if `lease_token` matches, preventing split-brain overwrites after lease expiry.
- **Retries & DLQ:** Transient failures retry with capped exponential backoff (`run_after`); permanent failures transition to `DEAD`.
- **Job Kinds:** `validate_image`, `cleanup_abandoned_multipart`, `cleanup_orphan_assets`, `send_submission_email`, `generate_export`, `bulk_publish`, `invalidate_cache`.

### 3.2 Transactional Outbox (`outbox`)
- Domain mutations (e.g. `POST /submit`) insert `outbox` rows with a unique `dedupe_key` in the **same** transaction.
- Dispatcher relays `outbox` events to `jobs` / email providers with at-least-once delivery semantics (and provider idempotency keys where supported).

---

## 4. Reliability, Backups & Operations

- **Latency Target:** Ordinary API `p95 < 300 ms` (excluding direct-to-R2 uploads and async exports).
- **Health Endpoints:** `/health/live` (process up) and `/health/ready` (DB pool reachable); expose zero secrets.
- **Graceful Shutdown:** Drains in-flight HTTP requests and releases worker job leases cleanly on `SIGTERM`.
- **Backups & Retention:** PostgreSQL Point-in-Time Recovery (PITR) with regular restore drills. Historical `submission_assets` and `submissions` are protected from ordinary lifecycle cleanup.

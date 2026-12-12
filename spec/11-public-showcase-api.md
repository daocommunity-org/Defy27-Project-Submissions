# 11 — Public Showcase API

## 1. Isolation & Projection Model

- **Unauthenticated Public Access:** The `/api/v1/showcase/...` routes are deliberately isolated from private operational APIs and require no authentication.
- **Sanitized Projection Only:** Queries read exclusively from `publications` (`unpublished_at IS NULL`) and published `awards`.
- **Strict Public Field Allowlist:** Public showcase cards and details expose **only**: `name`, `shortDescription`, `description`, `howItsMade`, photos (`logoUrl`, `coverUrl`, `gallery`), `demoVideoUrl`, `liveDemoUrl`, `sourceCodeUrl`, `track`, and published `awards` (`trackAwards` and `sponsorAwards`). Technologies, blockchain deployments/chains, team member names, sponsor applications, feedback, ratings, emails, internal object keys, and invite codes are **never** exposed.
- **Respects Consent & Release:** Only eligible (`disqualified_at IS NULL`), `publication_consent = true` submissions published by `ADMIN` (after `showcase_release_at`) appear.

---

## 2. Public Showcase Endpoints

| Method | Route | Description |
|---|---|---|
| `GET` | `/api/v1/showcase/events` | Paginated list of events with published showcase metadata |
| `GET` | `/api/v1/showcase/{eventSlug}/projects` | Paginated, searchable, filterable published project cards |
| `GET` | `/api/v1/showcase/{eventSlug}/projects/{projectSlug}` | Full published project detail |
| `GET` | `/api/v1/showcase/{eventSlug}/filters` | Available tracks and sponsors with published counts |
| `GET` | `/api/v1/showcase/{eventSlug}/awards` | Paginated published **Track Winners** and **Sponsor Winners** (including prize amounts) |
| `GET` | `/api/v1/showcase/{eventSlug}/projects/{projectSlug}/assets/{assetId}` | Public asset delivery (verified against published version; `404` otherwise) |

---

## 3. Listing, Search & Pagination Contract

### `GET /api/v1/showcase/{eventSlug}/projects`
Example:
`/api/v1/showcase/my-hackathon/projects?page=1&limit=24&q=wallet&track=infra&sponsor=example&winner=true&sort=newest`

#### Query Parameters
- **Pagination (Offset Mode — Default):**
  - `page` (integer ≥ 1, default `1`), `limit` (integer `1`–`60`, default `24`).
  - `offset = (page - 1) * limit`. Offsets `> 100,000` are rejected (`400`) with guidance to use `cursor` mode.
  - Out-of-range pages return `200 OK` with `items: []` and accurate `pagination` totals (not `404`).
- **Pagination (Cursor Mode — Optional):**
  - `cursor` (opaque signed keyset cursor): Cannot be combined with `page` (`400`). Binds `eventSlug`, filter hash, `sort`, and last ordered tuple. Returns `hasNext` and `nextCursor` (omits `totalItems`). Invalid/expired cursor returns `400`.
- **Search (`q`):**
  - Trimmed, max 100 chars. Parameterized `websearch_to_tsquery('simple', ...)` against `publications.search_document` (derived from public `name`, `shortDescription`, `description`, and `howItsMade`).
- **Filters:**
  - `AND` across categories; `OR` within repeated values of the same category (e.g. `?track=infra&track=defi`).
  - `track` (track slug), `sponsor` (sponsor slug, matches published sponsor winners), `winner` (`true` | `false`).
- **Sort (`sort`):**
  - Whitelisted: `newest` (`published_at DESC, project_id DESC`), `oldest` (`published_at ASC, project_id ASC`), `name` (`lower(name) ASC, project_id ASC`).

#### Response (`200 OK` — Offset Mode)
```json
{
  "items": [
    {
      "slug": "nexus",
      "name": "Nexus",
      "shortDescription": "Coordination for autonomous applications.",
      "track": { "slug": "infra", "name": "Infrastructure" },
      "logoUrl": "https://media.example/logo.webp",
      "coverUrl": "https://media.example/cover.webp",
      "trackAwards": [
        { "title": "1st Place — Infrastructure", "rank": 1, "trackSlug": "infra" }
      ],
      "sponsorAwards": [
        { "title": "Best SDK Integration", "rank": 1, "sponsor": { "slug": "example", "name": "Example Sponsor" }, "amountMinor": 500000, "currency": "USD" }
      ],
      "publishedAt": "2026-12-11T12:00:00Z"
    }
  ],
  "pagination": {
    "page": 1,
    "limit": 24,
    "totalItems": 83,
    "totalPages": 4,
    "hasNext": true,
    "hasPrevious": false
  }
}
```

---

## 4. Detail & Caching Contract

### `GET /api/v1/showcase/{eventSlug}/projects/{projectSlug}`
- **Response (`200 OK`):** Returns **only** `name`, `slug`, `track`, `shortDescription`, `description` / `howItsMade` (Markdown and/or sanitized HTML), `logoUrl`, `coverUrl`, ordered `gallery` (URLs + captions), canonical `demoVideoUrl`, `sourceCodeUrl`, `liveDemoUrl`, published `trackAwards`, published `sponsorAwards` (with prize amount/currency), and `publishedAt`. Does **not** return `technologies`, `chains`/`deployments`, `team` member names, `continuationIntent`/`futurePlans`, or private sponsor feedback/ratings.
- **Errors:** `404 NOT_FOUND` if unpublished, disqualified, or unknown slug.
- **Caching:** Public projections and assets use short TTLs or versioned cache keys (`Cache-Control: public, max-age=60`). List, detail, and filter caches are invalidated atomically on publish, unpublish, or award changes.

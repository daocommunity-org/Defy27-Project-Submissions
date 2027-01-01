# Defy '27 Frontend (`frontend/`)

Next.js (App Router) + TypeScript + Tailwind CSS v4 + `shadcn/ui` + Axios + TanStack Query frontend for the Defy '27 hackathon project submissions platform.

## Setup

```bash
cd frontend
cp .env.example .env.local
npm install
npm run dev
```

Runs on `http://localhost:5173` to match the backend's default `FRONTEND_ORIGIN`.

## Structure

- `src/app/(public)/` — Public landing & directory routes (`/`, `/showcase`, `/showcase/[slug]`, `/tracks`, `/tracks/[trackId]`, `/sponsors`, `/sponsors/[sponsorId]`, `/users/[userId]`)
- `src/app/(auth)/` — Authentication routes (`/login`)
- `src/app/(participant)/` — Participant portal (`/participant`, `/participant/team`, `/participant/project`, `/participant/profile`)
- `src/app/(sponsor)/` — Sponsor portal (`/sponsor`, `/sponsor/projects`, `/sponsor/projects/[projectId]`, `/sponsor/profile`)
- `src/app/(oc)/` — Organizer console (`/oc`, `/oc/access`, `/oc/sponsors`, `/oc/teams`, `/oc/teams/[teamId]`, `/oc/projects`, `/oc/projects/[projectId]`, `/oc/profile`)
- `src/app/(admin)/` — Root Admin console (`/admin`, `/admin/event`, `/admin/access`, `/admin/sponsors`, `/admin/tracks`, `/admin/teams`, `/admin/teams/[teamId]`, `/admin/projects`, `/admin/projects/[projectId]`, `/admin/profile`)
- `src/lib/api/` — Axios instance with CSRF + error interceptors (`axios.ts`), bare `csrfClient` (`csrf.ts`), `ApiError` (`error.ts`), shared CSV blob download helper (`csv-download.ts`), domain API modules (`auth`, `event`, `users`, `teams`, `tracks`, `projects`, `media`, `showcase`, `sponsors`, `sponsor`, `admin/*`)
- `src/lib/media/` — Client-side image-to-WebP conversion helper
- `src/lib/projects/` — Submission readiness checklist labels and step mapping
- `src/lib/query/` — Centralized TanStack Query key factory (`keys.ts`)
- `src/hooks/queries/` & `src/hooks/mutations/` — TanStack Query hooks
- `src/components/providers/` — Client providers (`QueryProvider`)
- `src/components/layout/` — Portal shells (`PublicShell`, `ParticipantShell`, `SponsorShell`, `OcShell`, `AdminShell`, `StaffShell`), aligned `PageHeader`, and `PaginationBar`
- `src/components/auth/` — Google login & authenticated portal shell components
- `src/components/public/` — Public landing, showcase gallery & detail, sponsors & tracks directory, and public builder profile views
- `src/components/sponsor/` — Sponsor portal views (overview, submitted projects directory, project detail)
- `src/components/admin/` — Admin & OC console views (overview, event settings, access & bulk import, sponsors, tracks & prizes, teams & detail, projects & detail)
- `src/components/participant/` — Participant overview and shared profile views
- `src/components/teams/` — Team onboarding, roster management, and leader action dialogs
- `src/components/projects/` — Multi-step project submission wizard, WebP uploader, tag list input, and step modules
- `src/components/ui/` — `shadcn/ui` primitives (`badge`, `button`, `card`, `dialog`, `input`, `label`, `separator`, `skeleton`, `textarea`)
- `src/types/api/` — TypeScript DTOs matching `docs/API.md`

## Scripts

- `npm run dev` — Start dev server on port `5173`
- `npm run lint` — Run ESLint
- `npm run typecheck` — Run `tsc --noEmit`
- `npm run build` — Production build

## Engineering Rules

See the **Frontend Guidelines** section in [`../AGENTS.md`](../AGENTS.md):

- Use **only** semantic color tokens defined in [`src/app/globals.css`](./src/app/globals.css).
- Use **Ubuntu** (`font-sans`) across the entire site and **Ubuntu Mono** (`font-mono`) for codes, addresses, emails, IDs, and slugs.
- Use **Axios + interceptors** (`src/lib/api/axios.ts`) and **TanStack Query** (`src/hooks/`) for all API calls.
- Keep `layout.tsx` and `page.tsx` as **Server Components**; isolate `"use client"` to interactive leaf components.

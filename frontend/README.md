# Defy '27 Frontend (`frontend/`)

Next.js (App Router) + TypeScript + Tailwind CSS v4 + `shadcn/ui` frontend scaffold configured with the global Defy '27 dark neon-green palette and **Ubuntu** typography.

## Setup

```bash
cd frontend
cp .env.example .env.local
npm install
npm run dev
```

Runs on `http://localhost:5173` to match the backend's default `FRONTEND_ORIGIN`.

## Scripts

- `npm run dev` — Start dev server on port `5173`
- `npm run lint` — Run ESLint
- `npm run typecheck` — Run `tsc --noEmit`
- `npm run build` — Production build

## Theme Rules

See the **Frontend Guidelines** section in [`../AGENTS.md`](../AGENTS.md):

- Use **only** semantic color tokens defined in [`src/app/globals.css`](./src/app/globals.css).
- Use **Ubuntu** (`font-sans`) across the entire site and **Ubuntu Mono** (`font-mono`) for codes, addresses, and slugs.

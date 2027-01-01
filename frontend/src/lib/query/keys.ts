import type { TrackKind } from "@/types/api/tracks";

export const queryKeys = {
  auth: {
    all: ["auth"] as const,
    me: () => [...queryKeys.auth.all, "me"] as const,
  },
  event: {
    all: ["event"] as const,
    detail: () => [...queryKeys.event.all, "detail"] as const,
  },
  users: {
    all: ["users"] as const,
    me: () => [...queryKeys.users.all, "me"] as const,
  },
  teams: {
    all: ["teams"] as const,
    me: () => [...queryKeys.teams.all, "me"] as const,
  },
  tracks: {
    all: ["tracks"] as const,
    list: (kind?: TrackKind) =>
      [...queryKeys.tracks.all, "list", kind ?? "ALL"] as const,
  },
  projects: {
    all: ["projects"] as const,
    me: () => [...queryKeys.projects.all, "me"] as const,
  },
} as const;

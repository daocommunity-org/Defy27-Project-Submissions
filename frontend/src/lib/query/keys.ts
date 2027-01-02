import type { ListAccessParams } from "@/lib/api/admin/access";
import type { ListAdminProjectsParams } from "@/lib/api/admin/projects";
import type { ListSponsorsParams } from "@/lib/api/admin/sponsors";
import type { ListAdminTeamsParams } from "@/lib/api/admin/teams";
import type { ListShowcaseProjectsParams } from "@/lib/api/showcase";
import type { ListSponsorProjectsParams } from "@/lib/api/sponsor";
import type { ListPublicSponsorsParams } from "@/lib/api/sponsors";
import type { ListTracksParams } from "@/lib/api/tracks";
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
    public: (userId: string) => [...queryKeys.users.all, "public", userId] as const,
  },
  teams: {
    all: ["teams"] as const,
    me: () => [...queryKeys.teams.all, "me"] as const,
  },
  tracks: {
    all: ["tracks"] as const,
    list: (kind?: TrackKind) =>
      [...queryKeys.tracks.all, "list", kind ?? "ALL"] as const,
    publicList: (params: ListTracksParams) =>
      [...queryKeys.tracks.all, "public-list", params] as const,
    detail: (trackId: string) =>
      [...queryKeys.tracks.all, "detail", trackId] as const,
  },
  showcase: {
    all: ["showcase"] as const,
    list: (params: ListShowcaseProjectsParams) =>
      [...queryKeys.showcase.all, "list", params] as const,
    detail: (slug: string) =>
      [...queryKeys.showcase.all, "detail", slug] as const,
  },
  sponsors: {
    all: ["sponsors"] as const,
    list: (params: ListPublicSponsorsParams) =>
      [...queryKeys.sponsors.all, "list", params] as const,
    detail: (sponsorId: string) =>
      [...queryKeys.sponsors.all, "detail", sponsorId] as const,
  },
  projects: {
    all: ["projects"] as const,
    me: () => [...queryKeys.projects.all, "me"] as const,
  },
  admin: {
    all: ["admin"] as const,
    stats: () => [...queryKeys.admin.all, "stats"] as const,
    sponsors: {
      all: () => [...queryKeys.admin.all, "sponsors"] as const,
      list: (params: ListSponsorsParams) =>
        [...queryKeys.admin.sponsors.all(), "list", params] as const,
    },
    access: {
      all: () => [...queryKeys.admin.all, "access"] as const,
      list: (params: ListAccessParams) =>
        [...queryKeys.admin.access.all(), "list", params] as const,
    },
    teams: {
      all: () => [...queryKeys.admin.all, "teams"] as const,
      list: (params: ListAdminTeamsParams) =>
        [...queryKeys.admin.teams.all(), "list", params] as const,
      detail: (teamId: string) =>
        [...queryKeys.admin.teams.all(), "detail", teamId] as const,
    },
    projects: {
      all: () => [...queryKeys.admin.all, "projects"] as const,
      list: (params: ListAdminProjectsParams) =>
        [...queryKeys.admin.projects.all(), "list", params] as const,
      detail: (projectId: string) =>
        [...queryKeys.admin.projects.all(), "detail", projectId] as const,
    },
  },
  sponsor: {
    all: ["sponsor"] as const,
    stats: () => [...queryKeys.sponsor.all, "stats"] as const,
    projects: {
      all: () => [...queryKeys.sponsor.all, "projects"] as const,
      list: (params: ListSponsorProjectsParams) =>
        [...queryKeys.sponsor.projects.all(), "list", params] as const,
      detail: (projectId: string) =>
        [...queryKeys.sponsor.projects.all(), "detail", projectId] as const,
    },
  },
} as const;

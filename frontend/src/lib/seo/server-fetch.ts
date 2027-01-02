import { apiUrl } from "@/lib/api/config";
import type { EventSettingsDto } from "@/types/api/event";
import type {
  ListPublicSponsorsResponse,
  ListShowcaseProjectsResponse,
  PublicProfileDto,
  PublicSponsorDetailDto,
  ShowcaseProjectDetailDto,
} from "@/types/api/public";
import type { ListTracksResponse, TrackDto } from "@/types/api/tracks";

/**
 * Fetches a public, unauthenticated API endpoint from a Next.js Server Component
 * with short revalidation. Returns `null` on non-2xx responses or network errors
 * so metadata generation and static builds never fail.
 */
async function fetchPublicJson<T>(path: string): Promise<T | null> {
  try {
    const res = await fetch(apiUrl(path), {
      next: { revalidate: 60 },
    });
    if (!res.ok) return null;
    return (await res.json()) as T;
  } catch {
    return null;
  }
}

export function fetchPublicEvent(): Promise<EventSettingsDto | null> {
  return fetchPublicJson<EventSettingsDto>("/api/v1/event");
}

export function fetchShowcaseProject(
  slug: string,
): Promise<ShowcaseProjectDetailDto | null> {
  return fetchPublicJson<ShowcaseProjectDetailDto>(
    `/api/v1/showcase/projects/${encodeURIComponent(slug)}`,
  );
}

export function fetchPublicTrack(trackId: string): Promise<TrackDto | null> {
  return fetchPublicJson<TrackDto>(
    `/api/v1/tracks/${encodeURIComponent(trackId)}`,
  );
}

export function fetchPublicSponsor(
  sponsorId: string,
): Promise<PublicSponsorDetailDto | null> {
  return fetchPublicJson<PublicSponsorDetailDto>(
    `/api/v1/sponsors/${encodeURIComponent(sponsorId)}`,
  );
}

export function fetchPublicUser(
  userId: string,
): Promise<PublicProfileDto | null> {
  return fetchPublicJson<PublicProfileDto>(
    `/api/v1/users/${encodeURIComponent(userId)}`,
  );
}

export function fetchPublicTracksPage(): Promise<ListTracksResponse | null> {
  return fetchPublicJson<ListTracksResponse>("/api/v1/tracks?page=1&limit=100");
}

export function fetchPublicSponsorsPage(): Promise<ListPublicSponsorsResponse | null> {
  return fetchPublicJson<ListPublicSponsorsResponse>(
    "/api/v1/sponsors?page=1&limit=100",
  );
}

export function fetchShowcaseProjectsPage(): Promise<ListShowcaseProjectsResponse | null> {
  return fetchPublicJson<ListShowcaseProjectsResponse>(
    "/api/v1/showcase/projects?page=1&limit=100",
  );
}

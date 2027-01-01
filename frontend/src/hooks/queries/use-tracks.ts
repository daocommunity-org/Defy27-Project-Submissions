import { useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import { getTrack, listTracks } from "@/lib/api/tracks";
import { queryKeys } from "@/lib/query/keys";
import type {
  ListTracksResponse,
  TrackDto,
  TrackKind,
} from "@/types/api/tracks";

export function useTracks(kind?: TrackKind, enabled = true) {
  return useQuery<ListTracksResponse, ApiError>({
    queryKey: queryKeys.tracks.list(kind),
    queryFn: () => listTracks({ kind, limit: 100 }),
    staleTime: 60_000,
    enabled,
  });
}

export function useTrack(trackId: string) {
  return useQuery<TrackDto, ApiError>({
    queryKey: queryKeys.tracks.detail(trackId),
    queryFn: () => getTrack(trackId),
    enabled: Boolean(trackId),
    staleTime: 60_000,
  });
}

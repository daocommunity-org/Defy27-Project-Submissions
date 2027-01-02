import { keepPreviousData, useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import {
  getTrack,
  listTracks,
  type ListTracksParams,
} from "@/lib/api/tracks";
import { queryKeys } from "@/lib/query/keys";
import type {
  ListTracksResponse,
  TrackDto,
  TrackKind,
} from "@/types/api/tracks";

async function listAllTracks(kind?: TrackKind): Promise<ListTracksResponse> {
  const first = await listTracks({ kind, page: 1, limit: 100 });
  if (first.pagination.totalPages <= 1) {
    return first;
  }
  const items = [...first.items];
  for (let page = 2; page <= first.pagination.totalPages; page += 1) {
    const next = await listTracks({ kind, page, limit: 100 });
    items.push(...next.items);
  }
  return {
    ...first,
    items,
  };
}

export function useTracks(kind?: TrackKind, enabled = true) {
  return useQuery<ListTracksResponse, ApiError>({
    queryKey: queryKeys.tracks.list(kind),
    queryFn: () => listAllTracks(kind),
    staleTime: 60_000,
    enabled,
  });
}

export function usePublicTracks(params: ListTracksParams) {
  return useQuery<ListTracksResponse, ApiError>({
    queryKey: queryKeys.tracks.publicList(params),
    queryFn: () => listTracks(params),
    placeholderData: keepPreviousData,
    staleTime: 60_000,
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

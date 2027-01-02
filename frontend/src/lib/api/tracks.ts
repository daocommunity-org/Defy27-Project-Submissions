import type {
  ListTracksResponse,
  TrackDto,
  TrackKind,
} from "@/types/api/tracks";
import { apiClient } from "./axios";

export interface ListTracksParams {
  kind?: TrackKind;
  sponsorId?: string;
  q?: string;
  limit?: number;
  page?: number;
}

export async function listTracks(
  params?: ListTracksParams,
): Promise<ListTracksResponse> {
  const { data } = await apiClient.get<ListTracksResponse>("/api/v1/tracks", {
    params: {
      page: params?.page ?? 1,
      limit: params?.limit ?? 100,
      ...(params?.kind ? { kind: params.kind } : {}),
      ...(params?.sponsorId ? { sponsorId: params.sponsorId } : {}),
      ...(params?.q?.trim() ? { q: params.q.trim() } : {}),
    },
  });
  return data;
}

export async function getTrack(trackId: string): Promise<TrackDto> {
  const { data } = await apiClient.get<TrackDto>(
    `/api/v1/tracks/${encodeURIComponent(trackId)}`,
  );
  return data;
}

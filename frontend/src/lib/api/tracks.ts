import type {
  ListTracksResponse,
  TrackDto,
  TrackKind,
} from "@/types/api/tracks";
import { apiClient } from "./axios";

export async function listTracks(params?: {
  kind?: TrackKind;
  limit?: number;
  page?: number;
}): Promise<ListTracksResponse> {
  const { data } = await apiClient.get<ListTracksResponse>("/api/v1/tracks", {
    params: {
      page: params?.page ?? 1,
      limit: params?.limit ?? 100,
      ...(params?.kind ? { kind: params.kind } : {}),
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

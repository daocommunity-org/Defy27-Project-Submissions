import type {
  CreateTrackPrizeRequest,
  CreateTrackRequest,
  UpdateTrackPrizeRequest,
  UpdateTrackRequest,
} from "@/types/api/admin";
import type { TrackDto, TrackPrizeDto } from "@/types/api/tracks";
import { apiClient } from "@/lib/api/axios";

export async function createAdminTrack(
  payload: CreateTrackRequest,
): Promise<TrackDto> {
  const { data } = await apiClient.post<TrackDto>(
    "/api/v1/admin/tracks",
    payload,
  );
  return data;
}

export async function updateAdminTrack(
  trackId: string,
  payload: UpdateTrackRequest,
): Promise<TrackDto> {
  const { data } = await apiClient.patch<TrackDto>(
    `/api/v1/admin/tracks/${encodeURIComponent(trackId)}`,
    payload,
  );
  return data;
}

export async function deleteAdminTrack(trackId: string): Promise<void> {
  await apiClient.delete(
    `/api/v1/admin/tracks/${encodeURIComponent(trackId)}`,
  );
}

export async function createAdminTrackPrize(
  trackId: string,
  payload: CreateTrackPrizeRequest,
): Promise<TrackPrizeDto> {
  const { data } = await apiClient.post<TrackPrizeDto>(
    `/api/v1/admin/tracks/${encodeURIComponent(trackId)}/prizes`,
    payload,
  );
  return data;
}

export async function updateAdminTrackPrize(
  trackId: string,
  prizeId: string,
  payload: UpdateTrackPrizeRequest,
): Promise<TrackPrizeDto> {
  const { data } = await apiClient.patch<TrackPrizeDto>(
    `/api/v1/admin/tracks/${encodeURIComponent(trackId)}/prizes/${encodeURIComponent(prizeId)}`,
    payload,
  );
  return data;
}

export async function deleteAdminTrackPrize(
  trackId: string,
  prizeId: string,
): Promise<void> {
  await apiClient.delete(
    `/api/v1/admin/tracks/${encodeURIComponent(trackId)}/prizes/${encodeURIComponent(prizeId)}`,
  );
}

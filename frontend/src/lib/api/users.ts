import type { PublicProfileDto } from "@/types/api/public";
import type { MyProfileDto, UpdateMyProfileRequest } from "@/types/api/users";
import { apiClient } from "./axios";

export async function getMyProfile(): Promise<MyProfileDto> {
  const { data } = await apiClient.get<MyProfileDto>("/api/v1/users/me");
  return data;
}

export async function updateMyProfile(
  payload: UpdateMyProfileRequest,
): Promise<MyProfileDto> {
  const { data } = await apiClient.patch<MyProfileDto>(
    "/api/v1/users/me",
    payload,
  );
  return data;
}

export async function getPublicProfile(
  userId: string,
): Promise<PublicProfileDto> {
  const { data } = await apiClient.get<PublicProfileDto>(
    `/api/v1/users/${encodeURIComponent(userId)}`,
  );
  return data;
}

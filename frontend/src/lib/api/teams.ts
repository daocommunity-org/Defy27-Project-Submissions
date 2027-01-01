import type {
  CreateTeamRequest,
  JoinTeamRequest,
  TeamDetailDto,
  UpdateTeamRequest,
} from "@/types/api/teams";
import { apiClient } from "./axios";
import { ApiError } from "./error";

export async function getMyTeam(): Promise<TeamDetailDto | null> {
  try {
    const { data } = await apiClient.get<TeamDetailDto>("/api/v1/teams/me");
    return data;
  } catch (err) {
    if (err instanceof ApiError && err.status === 404) {
      return null;
    }
    throw err;
  }
}

export async function createTeam(
  payload: CreateTeamRequest,
): Promise<TeamDetailDto> {
  const { data } = await apiClient.post<TeamDetailDto>("/api/v1/teams", payload);
  return data;
}

export async function joinTeam(
  payload: JoinTeamRequest,
): Promise<TeamDetailDto> {
  const { data } = await apiClient.post<TeamDetailDto>(
    "/api/v1/teams/join",
    payload,
  );
  return data;
}

export async function leaveTeam(): Promise<void> {
  await apiClient.post("/api/v1/teams/leave");
}

export async function updateTeam(
  teamId: string,
  payload: UpdateTeamRequest,
): Promise<TeamDetailDto> {
  const { data } = await apiClient.patch<TeamDetailDto>(
    `/api/v1/teams/${encodeURIComponent(teamId)}`,
    payload,
  );
  return data;
}

export async function removeTeamMember(
  teamId: string,
  userId: string,
): Promise<void> {
  await apiClient.delete(
    `/api/v1/teams/${encodeURIComponent(teamId)}/members/${encodeURIComponent(userId)}`,
  );
}

export async function disbandTeam(teamId: string): Promise<void> {
  await apiClient.delete(`/api/v1/teams/${encodeURIComponent(teamId)}`);
}

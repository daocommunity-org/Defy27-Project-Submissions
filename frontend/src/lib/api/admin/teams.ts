import type {
  AdminTeamDto,
  AdminTransferLeaderRequest,
  ListAdminTeamsResponse,
  ReasonRequest,
} from "@/types/api/admin";
import { apiClient } from "@/lib/api/axios";

export interface ListAdminTeamsParams {
  q?: string;
  validSize?: boolean;
  page?: number;
  limit?: number;
}

export async function listAdminTeams(
  params: ListAdminTeamsParams = {},
): Promise<ListAdminTeamsResponse> {
  const { data } = await apiClient.get<ListAdminTeamsResponse>(
    "/api/v1/admin/teams",
    {
      params: {
        page: params.page ?? 1,
        limit: params.limit ?? 25,
        ...(params.q?.trim() ? { q: params.q.trim() } : {}),
        ...(params.validSize !== undefined
          ? { validSize: params.validSize }
          : {}),
      },
    },
  );
  return data;
}

export async function getAdminTeam(teamId: string): Promise<AdminTeamDto> {
  const { data } = await apiClient.get<AdminTeamDto>(
    `/api/v1/admin/teams/${encodeURIComponent(teamId)}`,
  );
  return data;
}

export async function transferAdminTeamLeader(
  teamId: string,
  payload: AdminTransferLeaderRequest,
): Promise<AdminTeamDto> {
  const { data } = await apiClient.post<AdminTeamDto>(
    `/api/v1/admin/teams/${encodeURIComponent(teamId)}/transfer-leader`,
    payload,
  );
  return data;
}

export async function disbandAdminTeam(
  teamId: string,
  payload: ReasonRequest,
): Promise<void> {
  await apiClient.delete(`/api/v1/admin/teams/${encodeURIComponent(teamId)}`, {
    data: payload,
  });
}

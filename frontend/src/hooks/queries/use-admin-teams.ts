import { useQuery } from "@tanstack/react-query";

import {
  getAdminTeam,
  listAdminTeams,
  type ListAdminTeamsParams,
} from "@/lib/api/admin/teams";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type { AdminTeamDto, ListAdminTeamsResponse } from "@/types/api/admin";

export function useAdminTeams(params: ListAdminTeamsParams = {}) {
  return useQuery<ListAdminTeamsResponse, ApiError>({
    queryKey: queryKeys.admin.teams.list(params),
    queryFn: () => listAdminTeams(params),
  });
}

export function useAdminTeam(teamId: string) {
  return useQuery<AdminTeamDto, ApiError>({
    queryKey: queryKeys.admin.teams.detail(teamId),
    queryFn: () => getAdminTeam(teamId),
    enabled: teamId.length > 0,
  });
}

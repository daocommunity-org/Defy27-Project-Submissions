import { useMutation, useQueryClient } from "@tanstack/react-query";

import {
  disbandAdminTeam,
  transferAdminTeamLeader,
} from "@/lib/api/admin/teams";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type {
  AdminTeamDto,
  AdminTransferLeaderRequest,
  ReasonRequest,
} from "@/types/api/admin";

export function useTransferAdminTeamLeader(teamId: string) {
  const queryClient = useQueryClient();
  return useMutation<AdminTeamDto, ApiError, AdminTransferLeaderRequest>({
    mutationFn: (payload) => transferAdminTeamLeader(teamId, payload),
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.admin.teams.detail(teamId), updated);
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.teams.all(),
      });
    },
  });
}

export function useDisbandAdminTeam(teamId: string) {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, ReasonRequest>({
    mutationFn: (payload) => disbandAdminTeam(teamId, payload),
    onSuccess: () => {
      queryClient.removeQueries({
        queryKey: queryKeys.admin.teams.detail(teamId),
      });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.teams.all(),
      });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
    },
  });
}

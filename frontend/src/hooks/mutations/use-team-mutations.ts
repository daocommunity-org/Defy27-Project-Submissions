import { useMutation, useQueryClient } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import {
  createTeam,
  disbandTeam,
  joinTeam,
  leaveTeam,
  removeTeamMember,
  updateTeam,
} from "@/lib/api/teams";
import { queryKeys } from "@/lib/query/keys";
import type {
  CreateTeamRequest,
  JoinTeamRequest,
  TeamDetailDto,
  UpdateTeamRequest,
} from "@/types/api/teams";

export function useCreateTeam() {
  const queryClient = useQueryClient();
  return useMutation<TeamDetailDto, ApiError, CreateTeamRequest>({
    mutationFn: createTeam,
    onSuccess: (team) => {
      queryClient.setQueryData(queryKeys.teams.me(), team);
      void queryClient.invalidateQueries({ queryKey: queryKeys.projects.me() });
    },
  });
}

export function useJoinTeam() {
  const queryClient = useQueryClient();
  return useMutation<TeamDetailDto, ApiError, JoinTeamRequest>({
    mutationFn: joinTeam,
    onSuccess: (team) => {
      queryClient.setQueryData(queryKeys.teams.me(), team);
      void queryClient.invalidateQueries({ queryKey: queryKeys.projects.me() });
    },
  });
}

export function useLeaveTeam() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, void>({
    mutationFn: leaveTeam,
    onSuccess: () => {
      queryClient.setQueryData(queryKeys.teams.me(), null);
      queryClient.setQueryData(queryKeys.projects.me(), null);
    },
  });
}

export function useUpdateTeam(teamId: string) {
  const queryClient = useQueryClient();
  return useMutation<TeamDetailDto, ApiError, UpdateTeamRequest>({
    mutationFn: (payload) => updateTeam(teamId, payload),
    onSuccess: (team) => {
      queryClient.setQueryData(queryKeys.teams.me(), team);
    },
  });
}

export function useRemoveTeamMember(teamId: string) {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (userId) => removeTeamMember(teamId, userId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.teams.me() });
    },
  });
}

export function useDisbandTeam(teamId: string) {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, void>({
    mutationFn: () => disbandTeam(teamId),
    onSuccess: () => {
      queryClient.setQueryData(queryKeys.teams.me(), null);
      queryClient.setQueryData(queryKeys.projects.me(), null);
    },
  });
}

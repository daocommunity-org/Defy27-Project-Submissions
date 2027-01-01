import { useMutation, useQueryClient } from "@tanstack/react-query";

import {
  assignProjectAward,
  disqualifyAdminProject,
  reinstateAdminProject,
  removeProjectAward,
} from "@/lib/api/admin/projects";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type {
  AdminProjectDetailDto,
  AwardProjectRequest,
  ProjectAwardDto,
  ReasonRequest,
} from "@/types/api/admin";

export function useAssignProjectAward(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation<ProjectAwardDto, ApiError, AwardProjectRequest>({
    mutationFn: (payload) => assignProjectAward(projectId, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.detail(projectId),
      });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
    },
  });
}

export function useRemoveProjectAward(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (prizeId) => removeProjectAward(projectId, prizeId),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.detail(projectId),
      });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
    },
  });
}

export function useDisqualifyAdminProject(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation<AdminProjectDetailDto, ApiError, ReasonRequest>({
    mutationFn: (payload) => disqualifyAdminProject(projectId, payload),
    onSuccess: (updated) => {
      queryClient.setQueryData(
        queryKeys.admin.projects.detail(projectId),
        updated,
      );
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
    },
  });
}

export function useReinstateAdminProject(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation<AdminProjectDetailDto, ApiError, ReasonRequest>({
    mutationFn: (payload) => reinstateAdminProject(projectId, payload),
    onSuccess: (updated) => {
      queryClient.setQueryData(
        queryKeys.admin.projects.detail(projectId),
        updated,
      );
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
    },
  });
}

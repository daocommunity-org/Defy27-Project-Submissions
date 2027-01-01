import { useMutation, useQueryClient } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import {
  createProject,
  submitMyProject,
  updateMyProject,
} from "@/lib/api/projects";
import { queryKeys } from "@/lib/query/keys";
import type {
  CreateProjectRequest,
  ProjectDetailDto,
  SubmitProjectRequest,
  UpdateProjectRequest,
} from "@/types/api/projects";

export function useCreateProject() {
  const queryClient = useQueryClient();
  return useMutation<ProjectDetailDto, ApiError, CreateProjectRequest | undefined>({
    mutationFn: (payload) => createProject(payload),
    onSuccess: (project) => {
      queryClient.setQueryData(queryKeys.projects.me(), project);
    },
  });
}

export function useUpdateMyProject() {
  const queryClient = useQueryClient();
  return useMutation<ProjectDetailDto, ApiError, UpdateProjectRequest>({
    mutationFn: updateMyProject,
    onSuccess: (project) => {
      queryClient.setQueryData(queryKeys.projects.me(), project);
    },
  });
}

export function useSubmitMyProject() {
  const queryClient = useQueryClient();
  return useMutation<ProjectDetailDto, ApiError, SubmitProjectRequest>({
    mutationFn: submitMyProject,
    onSuccess: (project) => {
      queryClient.setQueryData(queryKeys.projects.me(), project);
    },
  });
}

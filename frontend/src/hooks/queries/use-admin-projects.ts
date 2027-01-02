import { useQuery } from "@tanstack/react-query";

import {
  getAdminProject,
  listAdminProjects,
  type ListAdminProjectsParams,
} from "@/lib/api/admin/projects";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type {
  AdminProjectDetailDto,
  ListAdminProjectsResponse,
} from "@/types/api/admin";

export function useAdminProjects(
  params: ListAdminProjectsParams = {},
  enabled = true,
) {
  return useQuery<ListAdminProjectsResponse, ApiError>({
    queryKey: queryKeys.admin.projects.list(params),
    queryFn: () => listAdminProjects(params),
    enabled,
  });
}

export function useAdminProject(projectId: string) {
  return useQuery<AdminProjectDetailDto, ApiError>({
    queryKey: queryKeys.admin.projects.detail(projectId),
    queryFn: () => getAdminProject(projectId),
    enabled: projectId.length > 0,
  });
}

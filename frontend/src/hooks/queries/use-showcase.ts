import { keepPreviousData, useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import {
  getShowcaseProject,
  listShowcaseProjects,
  type ListShowcaseProjectsParams,
} from "@/lib/api/showcase";
import { queryKeys } from "@/lib/query/keys";
import type {
  ListShowcaseProjectsResponse,
  ShowcaseProjectDetailDto,
} from "@/types/api/public";

export function useShowcaseProjects(
  params: ListShowcaseProjectsParams,
  enabled = true,
) {
  return useQuery<ListShowcaseProjectsResponse, ApiError>({
    queryKey: queryKeys.showcase.list(params),
    queryFn: () => listShowcaseProjects(params),
    placeholderData: keepPreviousData,
    enabled,
  });
}

export function useShowcaseProject(slug: string) {
  return useQuery<ShowcaseProjectDetailDto, ApiError>({
    queryKey: queryKeys.showcase.detail(slug),
    queryFn: () => getShowcaseProject(slug),
    enabled: Boolean(slug),
  });
}

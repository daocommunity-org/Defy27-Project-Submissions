import { keepPreviousData, useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import {
  getSponsorProject,
  listSponsorProjects,
  type ListSponsorProjectsParams,
} from "@/lib/api/sponsor";
import { queryKeys } from "@/lib/query/keys";
import type {
  ListSponsorProjectsResponse,
  SponsorProjectDetailDto,
} from "@/types/api/sponsor";

export function useSponsorProjects(params: ListSponsorProjectsParams) {
  return useQuery<ListSponsorProjectsResponse, ApiError>({
    queryKey: queryKeys.sponsor.projects.list(params),
    queryFn: () => listSponsorProjects(params),
    placeholderData: keepPreviousData,
  });
}

export function useSponsorProject(projectId: string) {
  return useQuery<SponsorProjectDetailDto, ApiError>({
    queryKey: queryKeys.sponsor.projects.detail(projectId),
    queryFn: () => getSponsorProject(projectId),
    enabled: Boolean(projectId),
  });
}

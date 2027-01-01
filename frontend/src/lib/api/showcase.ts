import { apiClient } from "@/lib/api/axios";
import { cleanQueryParams } from "@/lib/api/csv-download";
import type {
  ListShowcaseProjectsResponse,
  ShowcaseProjectDetailDto,
} from "@/types/api/public";

export interface ListShowcaseProjectsParams {
  mainTrackId?: string;
  sponsorTrackId?: string;
  chain?: string;
  winnersOnly?: boolean;
  q?: string;
  page?: number;
  limit?: number;
}

export async function listShowcaseProjects(
  params?: ListShowcaseProjectsParams,
): Promise<ListShowcaseProjectsResponse> {
  const { data } = await apiClient.get<ListShowcaseProjectsResponse>(
    "/api/v1/showcase/projects",
    {
      params: cleanQueryParams(
        params as Record<string, string | boolean | number | undefined>,
      ),
    },
  );
  return data;
}

export async function getShowcaseProject(
  slug: string,
): Promise<ShowcaseProjectDetailDto> {
  const { data } = await apiClient.get<ShowcaseProjectDetailDto>(
    `/api/v1/showcase/projects/${encodeURIComponent(slug)}`,
  );
  return data;
}

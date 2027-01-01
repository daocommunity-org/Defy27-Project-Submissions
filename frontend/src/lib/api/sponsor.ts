import { apiClient } from "@/lib/api/axios";
import {
  cleanQueryParams,
  downloadCsv,
  type CsvExportResult,
} from "@/lib/api/csv-download";
import type {
  ListSponsorProjectsResponse,
  SponsorProjectDetailDto,
  SponsorStatsResponse,
} from "@/types/api/sponsor";

export interface ListSponsorProjectsParams {
  appliedToUs?: boolean;
  trackId?: string;
  mainTrackId?: string;
  chain?: string;
  q?: string;
  page?: number;
  limit?: number;
}

export type ExportSponsorProjectsParams = Omit<
  ListSponsorProjectsParams,
  "page" | "limit"
>;

export async function getSponsorStats(): Promise<SponsorStatsResponse> {
  const { data } = await apiClient.get<SponsorStatsResponse>(
    "/api/v1/sponsor/stats",
  );
  return data;
}

export async function listSponsorProjects(
  params?: ListSponsorProjectsParams,
): Promise<ListSponsorProjectsResponse> {
  const { data } = await apiClient.get<ListSponsorProjectsResponse>(
    "/api/v1/sponsor/projects",
    {
      params: cleanQueryParams(
        params as Record<string, string | boolean | number | undefined>,
      ),
    },
  );
  return data;
}

export async function getSponsorProject(
  projectId: string,
): Promise<SponsorProjectDetailDto> {
  const { data } = await apiClient.get<SponsorProjectDetailDto>(
    `/api/v1/sponsor/projects/${encodeURIComponent(projectId)}`,
  );
  return data;
}

export async function downloadSponsorProjectsCsv(
  params?: ExportSponsorProjectsParams,
): Promise<CsvExportResult> {
  return downloadCsv("/api/v1/sponsor/projects/export", "sponsor-projects.csv", {
    appliedToUs: params?.appliedToUs,
    trackId: params?.trackId,
    mainTrackId: params?.mainTrackId,
    chain: params?.chain,
    q: params?.q,
  });
}

import { apiClient } from "@/lib/api/axios";
import { downloadCsv, type CsvExportResult } from "@/lib/api/csv-download";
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

function buildProjectParams(
  params?: ListSponsorProjectsParams,
): Record<string, string | boolean | number> | undefined {
  if (!params) return undefined;
  const query: Record<string, string | boolean | number> = {};
  if (typeof params.appliedToUs === "boolean") {
    query.appliedToUs = params.appliedToUs;
  }
  if (params.trackId?.trim()) query.trackId = params.trackId.trim();
  if (params.mainTrackId?.trim()) query.mainTrackId = params.mainTrackId.trim();
  if (params.chain?.trim()) query.chain = params.chain.trim();
  if (params.q?.trim()) query.q = params.q.trim();
  if (params.page !== undefined) query.page = params.page;
  if (params.limit !== undefined) query.limit = params.limit;
  return Object.keys(query).length > 0 ? query : undefined;
}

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
    { params: buildProjectParams(params) },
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

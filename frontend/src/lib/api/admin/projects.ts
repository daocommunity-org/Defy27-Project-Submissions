import type {
  AdminProjectDetailDto,
  AwardProjectRequest,
  ListAdminProjectsResponse,
  ProjectAwardDto,
  ReasonRequest,
} from "@/types/api/admin";
import type { ProjectStatus } from "@/types/api/projects";
import { apiClient } from "@/lib/api/axios";

export interface ListAdminProjectsParams {
  q?: string;
  status?: ProjectStatus;
  mainTrackId?: string;
  sponsorTrackId?: string;
  hasAwards?: boolean;
  page?: number;
  limit?: number;
}

export async function listAdminProjects(
  params: ListAdminProjectsParams = {},
): Promise<ListAdminProjectsResponse> {
  const { data } = await apiClient.get<ListAdminProjectsResponse>(
    "/api/v1/admin/projects",
    {
      params: {
        page: params.page ?? 1,
        limit: params.limit ?? 25,
        ...(params.q?.trim() ? { q: params.q.trim() } : {}),
        ...(params.status ? { status: params.status } : {}),
        ...(params.mainTrackId ? { mainTrackId: params.mainTrackId } : {}),
        ...(params.sponsorTrackId
          ? { sponsorTrackId: params.sponsorTrackId }
          : {}),
        ...(params.hasAwards !== undefined
          ? { hasAwards: params.hasAwards }
          : {}),
      },
    },
  );
  return data;
}

export async function getAdminProject(
  projectId: string,
): Promise<AdminProjectDetailDto> {
  const { data } = await apiClient.get<AdminProjectDetailDto>(
    `/api/v1/admin/projects/${encodeURIComponent(projectId)}`,
  );
  return data;
}

export async function assignProjectAward(
  projectId: string,
  payload: AwardProjectRequest,
): Promise<ProjectAwardDto> {
  const { data } = await apiClient.post<ProjectAwardDto>(
    `/api/v1/admin/projects/${encodeURIComponent(projectId)}/awards`,
    payload,
  );
  return data;
}

export async function removeProjectAward(
  projectId: string,
  prizeId: string,
): Promise<void> {
  await apiClient.delete(
    `/api/v1/admin/projects/${encodeURIComponent(projectId)}/awards/${encodeURIComponent(prizeId)}`,
  );
}

export async function disqualifyAdminProject(
  projectId: string,
  payload: ReasonRequest,
): Promise<AdminProjectDetailDto> {
  const { data } = await apiClient.post<AdminProjectDetailDto>(
    `/api/v1/admin/projects/${encodeURIComponent(projectId)}/disqualify`,
    payload,
  );
  return data;
}

export async function reinstateAdminProject(
  projectId: string,
  payload: ReasonRequest,
): Promise<AdminProjectDetailDto> {
  const { data } = await apiClient.post<AdminProjectDetailDto>(
    `/api/v1/admin/projects/${encodeURIComponent(projectId)}/reinstate`,
    payload,
  );
  return data;
}

import type {
  CreateSponsorRequest,
  ListSponsorsResponse,
  SponsorDto,
  UpdateSponsorRequest,
} from "@/types/api/admin";
import { apiClient } from "@/lib/api/axios";

export interface ListSponsorsParams {
  q?: string;
  page?: number;
  limit?: number;
}

export async function listAdminSponsors(
  params: ListSponsorsParams = {},
): Promise<ListSponsorsResponse> {
  const { data } = await apiClient.get<ListSponsorsResponse>(
    "/api/v1/admin/sponsors",
    {
      params: {
        page: params.page ?? 1,
        limit: params.limit ?? 25,
        ...(params.q?.trim() ? { q: params.q.trim() } : {}),
      },
    },
  );
  return data;
}

export async function createAdminSponsor(
  payload: CreateSponsorRequest,
): Promise<SponsorDto> {
  const { data } = await apiClient.post<SponsorDto>(
    "/api/v1/admin/sponsors",
    payload,
  );
  return data;
}

export async function updateAdminSponsor(
  sponsorId: string,
  payload: UpdateSponsorRequest,
): Promise<SponsorDto> {
  const { data } = await apiClient.patch<SponsorDto>(
    `/api/v1/admin/sponsors/${encodeURIComponent(sponsorId)}`,
    payload,
  );
  return data;
}

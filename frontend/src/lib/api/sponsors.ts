import { apiClient } from "@/lib/api/axios";
import { cleanQueryParams } from "@/lib/api/csv-download";
import type {
  ListPublicSponsorsResponse,
  PublicSponsorDetailDto,
} from "@/types/api/public";

export interface ListPublicSponsorsParams {
  q?: string;
  page?: number;
  limit?: number;
}

export async function listPublicSponsors(
  params?: ListPublicSponsorsParams,
): Promise<ListPublicSponsorsResponse> {
  const { data } = await apiClient.get<ListPublicSponsorsResponse>(
    "/api/v1/sponsors",
    {
      params: cleanQueryParams(
        params as Record<string, string | boolean | number | undefined>,
      ),
    },
  );
  return data;
}

export async function getPublicSponsor(
  sponsorId: string,
): Promise<PublicSponsorDetailDto> {
  const { data } = await apiClient.get<PublicSponsorDetailDto>(
    `/api/v1/sponsors/${encodeURIComponent(sponsorId)}`,
  );
  return data;
}

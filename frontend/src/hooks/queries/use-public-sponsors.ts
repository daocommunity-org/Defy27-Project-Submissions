import { keepPreviousData, useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import {
  getPublicSponsor,
  listPublicSponsors,
  type ListPublicSponsorsParams,
} from "@/lib/api/sponsors";
import { queryKeys } from "@/lib/query/keys";
import type {
  ListPublicSponsorsResponse,
  PublicSponsorDetailDto,
} from "@/types/api/public";

export function usePublicSponsors(params: ListPublicSponsorsParams) {
  return useQuery<ListPublicSponsorsResponse, ApiError>({
    queryKey: queryKeys.sponsors.list(params),
    queryFn: () => listPublicSponsors(params),
    placeholderData: keepPreviousData,
    staleTime: 60_000,
  });
}

export function usePublicSponsor(sponsorId: string) {
  return useQuery<PublicSponsorDetailDto, ApiError>({
    queryKey: queryKeys.sponsors.detail(sponsorId),
    queryFn: () => getPublicSponsor(sponsorId),
    enabled: Boolean(sponsorId),
    staleTime: 60_000,
  });
}

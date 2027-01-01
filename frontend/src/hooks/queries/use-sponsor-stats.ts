import { useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import { getSponsorStats } from "@/lib/api/sponsor";
import { queryKeys } from "@/lib/query/keys";
import type { SponsorStatsResponse } from "@/types/api/sponsor";

export function useSponsorStats() {
  return useQuery<SponsorStatsResponse, ApiError>({
    queryKey: queryKeys.sponsor.stats(),
    queryFn: getSponsorStats,
    staleTime: 30_000,
  });
}

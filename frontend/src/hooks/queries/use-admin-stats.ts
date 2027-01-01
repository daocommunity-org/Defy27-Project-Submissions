import { useQuery } from "@tanstack/react-query";

import { getAdminStats } from "@/lib/api/admin/stats";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type { AdminStatsResponse } from "@/types/api/admin";

export function useAdminStats() {
  return useQuery<AdminStatsResponse, ApiError>({
    queryKey: queryKeys.admin.stats(),
    queryFn: getAdminStats,
  });
}

import type { AdminStatsResponse } from "@/types/api/admin";
import { apiClient } from "@/lib/api/axios";

export async function getAdminStats(): Promise<AdminStatsResponse> {
  const { data } = await apiClient.get<AdminStatsResponse>(
    "/api/v1/admin/stats",
  );
  return data;
}

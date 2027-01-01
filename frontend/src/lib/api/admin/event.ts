import type { UpdateEventSettingsRequest } from "@/types/api/admin";
import type { EventSettingsDto } from "@/types/api/event";
import { apiClient } from "@/lib/api/axios";

export async function updateAdminEvent(
  payload: UpdateEventSettingsRequest,
): Promise<EventSettingsDto> {
  const { data } = await apiClient.patch<EventSettingsDto>(
    "/api/v1/admin/event",
    payload,
  );
  return data;
}

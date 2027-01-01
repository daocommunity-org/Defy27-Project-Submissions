import type { EventSettingsDto } from "@/types/api/event";
import { apiClient } from "./axios";
import { ApiError } from "./error";

export async function getEvent(): Promise<EventSettingsDto | null> {
  try {
    const { data } = await apiClient.get<EventSettingsDto>("/api/v1/event");
    return data;
  } catch (err) {
    if (err instanceof ApiError && err.status === 404) {
      return null;
    }
    throw err;
  }
}

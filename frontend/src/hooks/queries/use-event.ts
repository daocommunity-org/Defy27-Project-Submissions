import { useQuery } from "@tanstack/react-query";

import { getEvent } from "@/lib/api/event";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type { EventSettingsDto } from "@/types/api/event";

export function useEvent() {
  return useQuery<EventSettingsDto | null, ApiError>({
    queryKey: queryKeys.event.detail(),
    queryFn: getEvent,
    staleTime: 60_000,
  });
}

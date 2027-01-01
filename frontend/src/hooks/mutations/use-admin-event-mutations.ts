import { useMutation, useQueryClient } from "@tanstack/react-query";

import { updateAdminEvent } from "@/lib/api/admin/event";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type { UpdateEventSettingsRequest } from "@/types/api/admin";
import type { EventSettingsDto } from "@/types/api/event";

export function useUpdateAdminEvent() {
  const queryClient = useQueryClient();
  return useMutation<EventSettingsDto, ApiError, UpdateEventSettingsRequest>({
    mutationFn: updateAdminEvent,
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.event.detail(), updated);
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
    },
  });
}

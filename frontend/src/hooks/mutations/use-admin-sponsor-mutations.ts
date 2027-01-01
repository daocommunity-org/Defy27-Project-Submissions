import { useMutation, useQueryClient } from "@tanstack/react-query";

import {
  createAdminSponsor,
  updateAdminSponsor,
} from "@/lib/api/admin/sponsors";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type {
  CreateSponsorRequest,
  SponsorDto,
  UpdateSponsorRequest,
} from "@/types/api/admin";

export function useCreateAdminSponsor() {
  const queryClient = useQueryClient();
  return useMutation<SponsorDto, ApiError, CreateSponsorRequest>({
    mutationFn: createAdminSponsor,
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.sponsors.all(),
      });
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

export function useUpdateAdminSponsor() {
  const queryClient = useQueryClient();
  return useMutation<
    SponsorDto,
    ApiError,
    { sponsorId: string; payload: UpdateSponsorRequest }
  >({
    mutationFn: ({ sponsorId, payload }) =>
      updateAdminSponsor(sponsorId, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.sponsors.all(),
      });
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

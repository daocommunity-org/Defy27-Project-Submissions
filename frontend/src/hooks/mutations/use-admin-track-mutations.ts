import { useMutation, useQueryClient } from "@tanstack/react-query";

import {
  createAdminTrack,
  createAdminTrackPrize,
  deleteAdminTrack,
  deleteAdminTrackPrize,
  updateAdminTrack,
  updateAdminTrackPrize,
} from "@/lib/api/admin/tracks";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type {
  CreateTrackPrizeRequest,
  CreateTrackRequest,
  UpdateTrackPrizeRequest,
  UpdateTrackRequest,
} from "@/types/api/admin";
import type { TrackDto, TrackPrizeDto } from "@/types/api/tracks";

export function useCreateAdminTrack() {
  const queryClient = useQueryClient();
  return useMutation<TrackDto, ApiError, CreateTrackRequest>({
    mutationFn: createAdminTrack,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

export function useUpdateAdminTrack() {
  const queryClient = useQueryClient();
  return useMutation<
    TrackDto,
    ApiError,
    { trackId: string; payload: UpdateTrackRequest }
  >({
    mutationFn: ({ trackId, payload }) => updateAdminTrack(trackId, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

export function useDeleteAdminTrack() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: deleteAdminTrack,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({ queryKey: queryKeys.admin.stats() });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

export function useCreateAdminTrackPrize() {
  const queryClient = useQueryClient();
  return useMutation<
    TrackPrizeDto,
    ApiError,
    { trackId: string; payload: CreateTrackPrizeRequest }
  >({
    mutationFn: ({ trackId, payload }) =>
      createAdminTrackPrize(trackId, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

export function useUpdateAdminTrackPrize() {
  const queryClient = useQueryClient();
  return useMutation<
    TrackPrizeDto,
    ApiError,
    { trackId: string; prizeId: string; payload: UpdateTrackPrizeRequest }
  >({
    mutationFn: ({ trackId, prizeId, payload }) =>
      updateAdminTrackPrize(trackId, prizeId, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

export function useDeleteAdminTrackPrize() {
  const queryClient = useQueryClient();
  return useMutation<void, ApiError, { trackId: string; prizeId: string }>({
    mutationFn: ({ trackId, prizeId }) =>
      deleteAdminTrackPrize(trackId, prizeId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.tracks.all });
      void queryClient.invalidateQueries({
        queryKey: queryKeys.admin.projects.all(),
      });
    },
  });
}

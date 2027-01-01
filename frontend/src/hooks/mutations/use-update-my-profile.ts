import { useMutation, useQueryClient } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import { updateMyProfile } from "@/lib/api/users";
import { queryKeys } from "@/lib/query/keys";
import type { MyProfileDto, UpdateMyProfileRequest } from "@/types/api/users";

export function useUpdateMyProfile() {
  const queryClient = useQueryClient();

  return useMutation<MyProfileDto, ApiError, UpdateMyProfileRequest>({
    mutationFn: updateMyProfile,
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.users.me(), updated);
      void queryClient.invalidateQueries({ queryKey: queryKeys.auth.me() });
      void queryClient.invalidateQueries({ queryKey: queryKeys.teams.me() });
    },
  });
}

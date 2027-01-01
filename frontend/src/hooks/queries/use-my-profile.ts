import { useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import { getMyProfile } from "@/lib/api/users";
import { queryKeys } from "@/lib/query/keys";
import type { MyProfileDto } from "@/types/api/users";

export function useMyProfile() {
  return useQuery<MyProfileDto, ApiError>({
    queryKey: queryKeys.users.me(),
    queryFn: getMyProfile,
  });
}

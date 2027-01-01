import { useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import { getPublicProfile } from "@/lib/api/users";
import { queryKeys } from "@/lib/query/keys";
import type { PublicProfileDto } from "@/types/api/public";

export function usePublicProfile(userId: string) {
  return useQuery<PublicProfileDto, ApiError>({
    queryKey: queryKeys.users.public(userId),
    queryFn: () => getPublicProfile(userId),
    enabled: Boolean(userId),
    staleTime: 60_000,
  });
}

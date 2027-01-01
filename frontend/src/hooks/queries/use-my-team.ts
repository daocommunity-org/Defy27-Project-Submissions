import { useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import { getMyTeam } from "@/lib/api/teams";
import { queryKeys } from "@/lib/query/keys";
import type { TeamDetailDto } from "@/types/api/teams";

export function useMyTeam() {
  return useQuery<TeamDetailDto | null, ApiError>({
    queryKey: queryKeys.teams.me(),
    queryFn: getMyTeam,
  });
}

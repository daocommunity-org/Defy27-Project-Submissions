import { useQuery } from "@tanstack/react-query";

import { getMe } from "@/lib/api/auth";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type { MeResponse } from "@/types/api/auth";

export function useMe() {
  return useQuery<MeResponse, ApiError>({
    queryKey: queryKeys.auth.me(),
    queryFn: getMe,
  });
}

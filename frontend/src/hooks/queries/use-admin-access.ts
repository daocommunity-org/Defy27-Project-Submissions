import { useQuery } from "@tanstack/react-query";

import {
  listAdminAccess,
  type ListAccessParams,
} from "@/lib/api/admin/access";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type { ListAccessResponse } from "@/types/api/admin";

export function useAdminAccess(params: ListAccessParams = {}) {
  return useQuery<ListAccessResponse, ApiError>({
    queryKey: queryKeys.admin.access.list(params),
    queryFn: () => listAdminAccess(params),
  });
}

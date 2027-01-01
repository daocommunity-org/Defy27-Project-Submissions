import { useQuery } from "@tanstack/react-query";

import {
  listAdminSponsors,
  type ListSponsorsParams,
} from "@/lib/api/admin/sponsors";
import type { ApiError } from "@/lib/api/error";
import { queryKeys } from "@/lib/query/keys";
import type { ListSponsorsResponse } from "@/types/api/admin";

export function useAdminSponsors(params: ListSponsorsParams = {}) {
  return useQuery<ListSponsorsResponse, ApiError>({
    queryKey: queryKeys.admin.sponsors.list(params),
    queryFn: () => listAdminSponsors(params),
  });
}

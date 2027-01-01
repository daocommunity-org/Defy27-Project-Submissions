import { useQuery } from "@tanstack/react-query";

import type { ApiError } from "@/lib/api/error";
import { getMyProject } from "@/lib/api/projects";
import { queryKeys } from "@/lib/query/keys";
import type { ProjectDetailDto } from "@/types/api/projects";

export function useMyProject(enabled = true) {
  return useQuery<ProjectDetailDto | null, ApiError>({
    queryKey: queryKeys.projects.me(),
    queryFn: getMyProject,
    enabled,
  });
}

import { useMutation } from "@tanstack/react-query";

import {
  downloadAdminProjectsCsv,
  downloadAdminTeamsCsv,
} from "@/lib/api/admin/exports";
import type { ApiError } from "@/lib/api/error";

export function useExportAdminTeamsCsv() {
  return useMutation<void, ApiError, void>({
    mutationFn: downloadAdminTeamsCsv,
  });
}

export function useExportAdminProjectsCsv() {
  return useMutation<void, ApiError, void>({
    mutationFn: downloadAdminProjectsCsv,
  });
}

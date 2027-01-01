import { useMutation } from "@tanstack/react-query";

import {
  downloadAdminProjectsCsv,
  downloadAdminTeamsCsv,
  type CsvExportResult,
} from "@/lib/api/admin/exports";
import type { ApiError } from "@/lib/api/error";

export function useExportAdminTeamsCsv() {
  return useMutation<CsvExportResult, ApiError, void>({
    mutationFn: downloadAdminTeamsCsv,
  });
}

export function useExportAdminProjectsCsv() {
  return useMutation<CsvExportResult, ApiError, void>({
    mutationFn: downloadAdminProjectsCsv,
  });
}

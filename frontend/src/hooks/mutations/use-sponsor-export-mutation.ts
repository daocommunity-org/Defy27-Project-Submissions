import { useMutation } from "@tanstack/react-query";

import type { CsvExportResult } from "@/lib/api/csv-download";
import type { ApiError } from "@/lib/api/error";
import {
  downloadSponsorProjectsCsv,
  type ExportSponsorProjectsParams,
} from "@/lib/api/sponsor";

export function useDownloadSponsorProjectsCsv() {
  return useMutation<CsvExportResult, ApiError, ExportSponsorProjectsParams | undefined>({
    mutationFn: (params) => downloadSponsorProjectsCsv(params),
  });
}

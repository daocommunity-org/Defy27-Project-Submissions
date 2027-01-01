import { downloadCsv, type CsvExportResult } from "@/lib/api/csv-download";

export type { CsvExportResult };

export async function downloadAdminTeamsCsv(): Promise<CsvExportResult> {
  return downloadCsv("/api/v1/admin/exports/teams", "teams.csv");
}

export async function downloadAdminProjectsCsv(): Promise<CsvExportResult> {
  return downloadCsv("/api/v1/admin/exports/projects", "projects.csv");
}

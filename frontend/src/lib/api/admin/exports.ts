import { AxiosHeaders, type RawAxiosHeaders } from "axios";

import { apiClient } from "@/lib/api/axios";

function extractFilename(
  headers: AxiosHeaders | RawAxiosHeaders | undefined,
  fallback: string,
): string {
  const raw = AxiosHeaders.from(headers).get("content-disposition");
  if (typeof raw !== "string") return fallback;
  const match = /filename="?([^";\n]+)"?/i.exec(raw);
  const name = match?.[1]?.trim();
  if (!name) return fallback;
  // Strip any directory separators for safety.
  return name.replace(/[/\\]/g, "_") || fallback;
}

function triggerBlobDownload(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export async function downloadAdminTeamsCsv(): Promise<void> {
  const response = await apiClient.get<Blob>("/api/v1/admin/exports/teams", {
    responseType: "blob",
    headers: { Accept: "text/csv" },
  });
  const filename = extractFilename(
    response.headers as AxiosHeaders | RawAxiosHeaders | undefined,
    "teams.csv",
  );
  triggerBlobDownload(response.data, filename);
}

export async function downloadAdminProjectsCsv(): Promise<void> {
  const response = await apiClient.get<Blob>(
    "/api/v1/admin/exports/projects",
    {
      responseType: "blob",
      headers: { Accept: "text/csv" },
    },
  );
  const filename = extractFilename(
    response.headers as AxiosHeaders | RawAxiosHeaders | undefined,
    "projects.csv",
  );
  triggerBlobDownload(response.data, filename);
}

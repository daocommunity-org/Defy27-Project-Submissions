import { AxiosHeaders, type RawAxiosHeaders } from "axios";

import { apiClient } from "@/lib/api/axios";

export interface CsvExportResult {
  truncated: boolean;
}

export type QueryParamsInput = Record<
  string,
  string | boolean | number | undefined
>;

function extractFilename(
  headers: AxiosHeaders | RawAxiosHeaders | undefined,
  fallback: string,
): string {
  const raw = AxiosHeaders.from(headers).get("content-disposition");
  if (typeof raw !== "string") return fallback;
  const match = /filename="?([^";\r\n]+)"?/i.exec(raw);
  const candidate = match?.[1]?.trim();
  if (!candidate) return fallback;
  const sanitized = candidate
    .replace(/[^a-zA-Z0-9._-]/g, "_")
    .replace(/^\.+/, "");
  return sanitized.length > 0 ? sanitized : fallback;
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

export function cleanQueryParams(
  params?: QueryParamsInput,
): Record<string, string | boolean | number> | undefined {
  if (!params) return undefined;
  const cleaned: Record<string, string | boolean | number> = {};
  for (const [key, value] of Object.entries(params)) {
    if (value === undefined) continue;
    if (typeof value === "string") {
      const trimmed = value.trim();
      if (!trimmed) continue;
      cleaned[key] = trimmed;
    } else {
      cleaned[key] = value;
    }
  }
  return Object.keys(cleaned).length > 0 ? cleaned : undefined;
}

export async function downloadCsv(
  path: string,
  fallbackFilename: string,
  params?: QueryParamsInput,
): Promise<CsvExportResult> {
  // JSON ErrorEnvelope blobs are normalized inside apiClient's response interceptor.
  const response = await apiClient.get<Blob>(path, {
    params: cleanQueryParams(params),
    responseType: "blob",
    headers: { Accept: "text/csv" },
  });
  const headers = response.headers as
    | AxiosHeaders
    | RawAxiosHeaders
    | undefined;
  const filename = extractFilename(headers, fallbackFilename);
  const truncated =
    AxiosHeaders.from(headers).get("x-export-truncated") === "true";
  triggerBlobDownload(response.data, filename);
  return { truncated };
}

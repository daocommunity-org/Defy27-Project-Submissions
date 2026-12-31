import type { CsrfResponse } from "@/types/api/auth";
import { apiUrl } from "./config";
import { ApiError } from "./error";

let cachedCsrfToken: string | null = null;
let inflightCsrf: Promise<string> | null = null;

export function clearCsrfToken(): void {
  cachedCsrfToken = null;
}

export async function getCsrfToken(forceRefresh = false): Promise<string> {
  if (!forceRefresh && cachedCsrfToken) {
    return cachedCsrfToken;
  }
  if (!forceRefresh && inflightCsrf) {
    return inflightCsrf;
  }

  const request = (async () => {
    const response = await fetch(apiUrl("/api/v1/auth/csrf"), {
      method: "GET",
      credentials: "include",
      cache: "no-store",
    });

    if (!response.ok) {
      throw await ApiError.fromResponse(response);
    }

    const data = (await response.json()) as CsrfResponse;
    cachedCsrfToken = data.csrfToken;
    return data.csrfToken;
  })().finally(() => {
    inflightCsrf = null;
  });

  inflightCsrf = request;
  return request;
}

import type { CsrfResponse } from "@/types/api/auth";
import { apiUrl } from "./config";
import { ApiError } from "./error";

let cachedCsrfToken: string | null = null;
let inflightCsrf: Promise<string> | null = null;
let generation = 0;

export function clearCsrfToken(): void {
  generation += 1;
  cachedCsrfToken = null;
  inflightCsrf = null;
}

function fetchFreshToken(): Promise<string> {
  if (inflightCsrf) {
    return inflightCsrf;
  }

  const requestGen = generation;
  const request: Promise<string> = (async () => {
    const response = await fetch(apiUrl("/api/v1/auth/csrf"), {
      method: "GET",
      credentials: "include",
      cache: "no-store",
    });

    if (!response.ok) {
      throw await ApiError.fromResponse(response);
    }

    const data = (await response.json()) as CsrfResponse;
    if (requestGen === generation) {
      cachedCsrfToken = data.csrfToken;
    }
    return data.csrfToken;
  })().finally(() => {
    if (inflightCsrf === request) {
      inflightCsrf = null;
    }
  });

  inflightCsrf = request;
  return request;
}

export async function getCsrfToken(): Promise<string> {
  if (cachedCsrfToken) {
    return cachedCsrfToken;
  }
  return fetchFreshToken();
}

/**
 * Refreshes the single server-side CSRF token, coalescing concurrent retries so
 * parallel writes receiving `403 CSRF_INVALID` do not rotate over each other.
 */
export async function refreshCsrfToken(failedToken?: string): Promise<string> {
  if (cachedCsrfToken && failedToken && cachedCsrfToken !== failedToken) {
    return cachedCsrfToken;
  }
  if (inflightCsrf) {
    return inflightCsrf;
  }
  generation += 1;
  cachedCsrfToken = null;
  return fetchFreshToken();
}

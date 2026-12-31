import axios from "axios";

import type { CsrfResponse } from "@/types/api/auth";
import { API_BASE_URL } from "./config";
import { ApiError } from "./error";

// Dedicated bare Axios instance with NO interceptors to prevent recursion on /auth/csrf.
// Do NOT add non-CORS-safelisted request headers like Cache-Control (backend sends it on the response).
const csrfClient = axios.create({
  baseURL: API_BASE_URL,
  withCredentials: true,
  timeout: 30_000,
  headers: {
    Accept: "application/json",
  },
});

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
  const request: Promise<string> = csrfClient
    .get<CsrfResponse>("/api/v1/auth/csrf")
    .then((response) => {
      const token = response.data?.csrfToken;
      if (typeof token !== "string" || token.length === 0) {
        throw new ApiError({
          status: response.status,
          code: "INVALID_CSRF_RESPONSE",
          message: "Server returned an invalid CSRF token response.",
        });
      }
      if (requestGen === generation) {
        cachedCsrfToken = token;
      }
      return token;
    })
    .catch((err: unknown) => {
      throw ApiError.fromAxiosError(err);
    })
    .finally(() => {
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

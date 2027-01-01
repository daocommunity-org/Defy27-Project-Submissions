import axios, {
  AxiosHeaders,
  type InternalAxiosRequestConfig,
  type RawAxiosHeaders,
} from "axios";

import type { ErrorEnvelope } from "@/types/api/common";
import { API_BASE_URL } from "./config";
import { getCsrfToken, refreshCsrfToken } from "./csrf";
import { ApiError } from "./error";

const UNSAFE_METHODS = new Set(["POST", "PATCH", "PUT", "DELETE"]);

interface RetriableAxiosConfig extends InternalAxiosRequestConfig {
  _csrfRetried?: boolean;
  _usedCsrfToken?: string;
}

export const apiClient = axios.create({
  baseURL: API_BASE_URL,
  withCredentials: true,
  timeout: 30_000,
  headers: {
    Accept: "application/json",
  },
});

apiClient.interceptors.request.use(async (config) => {
  const retriable = config as RetriableAxiosConfig;
  const headers = AxiosHeaders.from(config.headers);
  const method = (config.method ?? "GET").toUpperCase();

  if (typeof FormData !== "undefined" && config.data instanceof FormData) {
    headers.delete("Content-Type");
  }

  if (UNSAFE_METHODS.has(method)) {
    const existing = headers.get("X-CSRF-Token");
    const token =
      typeof existing === "string" && existing.length > 0
        ? existing
        : await getCsrfToken();
    retriable._usedCsrfToken = token;
    headers.set("X-CSRF-Token", token);
  }

  retriable.headers = headers;
  return retriable;
});

async function parseApiError(error: unknown): Promise<ApiError> {
  if (
    axios.isAxiosError(error) &&
    error.response &&
    typeof Blob !== "undefined" &&
    error.response.data instanceof Blob
  ) {
    const contentType = AxiosHeaders.from(
      error.response.headers as AxiosHeaders | RawAxiosHeaders | undefined,
    ).get("content-type");
    if (
      typeof contentType === "string" &&
      contentType.toLowerCase().includes("json")
    ) {
      try {
        const text = await error.response.data.text();
        const parsed = JSON.parse(text) as Partial<ErrorEnvelope>;
        if (parsed.error && typeof parsed.error.code === "string") {
          return new ApiError({
            status: error.response.status,
            code: parsed.error.code,
            message:
              parsed.error.message ||
              error.response.statusText ||
              "Request failed",
            fields: Array.isArray(parsed.error.fields)
              ? parsed.error.fields
              : [],
            requestId: parsed.error.requestId,
          });
        }
      } catch {
        // Fall through to standard normalization
      }
    }
  }
  return ApiError.fromAxiosError(error);
}

apiClient.interceptors.response.use(
  (response) => response,
  async (error: unknown) => {
    const apiError = await parseApiError(error);

    if (axios.isAxiosError(error) && error.config) {
      const config = error.config as RetriableAxiosConfig;
      const method = (config.method ?? "GET").toUpperCase();
      if (
        UNSAFE_METHODS.has(method) &&
        !config._csrfRetried &&
        apiError.status === 403 &&
        apiError.code === "CSRF_INVALID"
      ) {
        config._csrfRetried = true;
        const freshToken = await refreshCsrfToken(config._usedCsrfToken);
        const headers = AxiosHeaders.from(config.headers);
        headers.set("X-CSRF-Token", freshToken);
        config.headers = headers;
        config._usedCsrfToken = freshToken;
        return apiClient.request(config);
      }
    }

    return Promise.reject(apiError);
  },
);

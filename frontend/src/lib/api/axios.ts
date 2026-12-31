import axios, { AxiosHeaders, type InternalAxiosRequestConfig } from "axios";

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

apiClient.interceptors.response.use(
  (response) => response,
  async (error: unknown) => {
    const apiError = ApiError.fromAxiosError(error);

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

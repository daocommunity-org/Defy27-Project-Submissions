import { apiUrl } from "./config";
import { getCsrfToken, refreshCsrfToken } from "./csrf";
import { ApiError } from "./error";

const UNSAFE_METHODS = new Set(["POST", "PATCH", "PUT", "DELETE"]);

export interface ApiFetchOptions extends Omit<RequestInit, "body"> {
  body?: unknown;
  skipCsrfRetry?: boolean;
}

export async function apiFetch<T>(
  path: string,
  options: ApiFetchOptions = {},
): Promise<T> {
  const { body, headers: extraHeaders, skipCsrfRetry, ...rest } = options;
  const method = (rest.method ?? "GET").toUpperCase();
  const isUnsafe = UNSAFE_METHODS.has(method);

  const headers = new Headers(extraHeaders);
  const isFormData =
    typeof FormData !== "undefined" && body instanceof FormData;

  let serializedBody: BodyInit | undefined;
  if (body !== undefined) {
    if (isFormData) {
      serializedBody = body;
    } else if (typeof body === "string") {
      if (!headers.has("Content-Type")) {
        headers.set("Content-Type", "application/json");
      }
      serializedBody = body;
    } else {
      if (!headers.has("Content-Type")) {
        headers.set("Content-Type", "application/json");
      }
      serializedBody = JSON.stringify(body);
    }
  }

  let usedCsrfToken: string | undefined;
  if (isUnsafe) {
    usedCsrfToken = headers.get("X-CSRF-Token") ?? (await getCsrfToken());
    headers.set("X-CSRF-Token", usedCsrfToken);
  }

  const response = await fetch(apiUrl(path), {
    ...rest,
    method,
    headers,
    body: serializedBody,
    credentials: "include",
    cache: rest.cache ?? "no-store",
  });

  if (response.status === 204) {
    return undefined as T;
  }

  if (!response.ok) {
    const error = await ApiError.fromResponse(response);
    if (
      isUnsafe &&
      !skipCsrfRetry &&
      error.status === 403 &&
      error.code === "CSRF_INVALID"
    ) {
      const freshToken = await refreshCsrfToken(usedCsrfToken);
      const retryHeaders = new Headers(extraHeaders);
      retryHeaders.set("X-CSRF-Token", freshToken);
      return apiFetch<T>(path, {
        ...options,
        headers: retryHeaders,
        skipCsrfRetry: true,
      });
    }
    throw error;
  }

  return (await response.json()) as T;
}

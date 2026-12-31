import { apiUrl } from "./config";
import { clearCsrfToken, getCsrfToken } from "./csrf";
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

  if (isUnsafe && !headers.has("X-CSRF-Token")) {
    const token = await getCsrfToken();
    headers.set("X-CSRF-Token", token);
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
      clearCsrfToken();
      await getCsrfToken(true);
      return apiFetch<T>(path, { ...options, skipCsrfRetry: true });
    }
    throw error;
  }

  return (await response.json()) as T;
}

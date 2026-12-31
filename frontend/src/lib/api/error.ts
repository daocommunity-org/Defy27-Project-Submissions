import axios, { AxiosHeaders, type RawAxiosHeaders } from "axios";

import type { ErrorEnvelope, FieldError } from "@/types/api/common";

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly fields: FieldError[];
  readonly requestId?: string;
  readonly retryAfterSecs?: number;

  constructor(params: {
    status: number;
    code: string;
    message: string;
    fields?: FieldError[];
    requestId?: string;
    retryAfterSecs?: number;
  }) {
    super(params.message);
    this.name = "ApiError";
    this.status = params.status;
    this.code = params.code;
    this.fields = params.fields ?? [];
    this.requestId = params.requestId;
    this.retryAfterSecs = params.retryAfterSecs;
  }

  static fromAxiosError(err: unknown): ApiError {
    if (err instanceof ApiError) {
      return err;
    }

    if (!axios.isAxiosError(err)) {
      return new ApiError({
        status: 0,
        code: "UNKNOWN_ERROR",
        message: err instanceof Error ? err.message : "Unexpected error",
      });
    }

    const response = err.response;
    if (!response) {
      return new ApiError({
        status: 0,
        code: "NETWORK_ERROR",
        message:
          "Unable to reach the API server. Please check your connection and try again.",
      });
    }

    const headers = AxiosHeaders.from(
      response.headers as AxiosHeaders | RawAxiosHeaders | undefined,
    );
    const rawRetry = headers.get("retry-after");
    const retryHeader =
      typeof rawRetry === "string" ? rawRetry.trim() : undefined;
    const retryAfterSecs =
      retryHeader && /^\d+$/.test(retryHeader)
        ? Math.max(1, Number.parseInt(retryHeader, 10))
        : undefined;

    const rawReqId = headers.get("x-request-id");
    const headerRequestId =
      typeof rawReqId === "string" && rawReqId.trim().length > 0
        ? rawReqId
        : undefined;

    const data = response.data as Partial<ErrorEnvelope> | undefined;
    if (data?.error && typeof data.error.code === "string") {
      return new ApiError({
        status: response.status,
        code: data.error.code,
        message: data.error.message || response.statusText || "Request failed",
        fields: Array.isArray(data.error.fields) ? data.error.fields : [],
        requestId: data.error.requestId ?? headerRequestId,
        retryAfterSecs,
      });
    }

    return new ApiError({
      status: response.status,
      code: "HTTP_ERROR",
      message: response.statusText || "Request failed",
      requestId: headerRequestId,
      retryAfterSecs,
    });
  }
}

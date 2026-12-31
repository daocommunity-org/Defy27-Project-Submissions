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

  static async fromResponse(response: Response): Promise<ApiError> {
    const retryHeader = response.headers.get("retry-after")?.trim();
    const retryAfterSecs =
      retryHeader && /^\d+$/.test(retryHeader)
        ? Math.max(1, Number.parseInt(retryHeader, 10))
        : undefined;
    const headerRequestId = response.headers.get("x-request-id") ?? undefined;

    try {
      const data = (await response.json()) as Partial<ErrorEnvelope>;
      if (data?.error && typeof data.error.code === "string") {
        return new ApiError({
          status: response.status,
          code: data.error.code,
          message: data.error.message ?? response.statusText,
          fields: Array.isArray(data.error.fields) ? data.error.fields : [],
          requestId: data.error.requestId ?? headerRequestId,
          retryAfterSecs,
        });
      }
    } catch {
      // Non-JSON error response; fall through to generic envelope.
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

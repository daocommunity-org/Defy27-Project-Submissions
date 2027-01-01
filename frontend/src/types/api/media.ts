export type MediaKind = "IMAGE" | "VIDEO";

export interface MediaUploadResponse {
  key: string;
  url: string;
  contentType: string;
  sizeBytes: number;
  kind: MediaKind;
}

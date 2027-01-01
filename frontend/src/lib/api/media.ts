import type { MediaUploadResponse } from "@/types/api/media";
import { apiClient } from "./axios";

export async function uploadImage(file: File): Promise<MediaUploadResponse> {
  const formData = new FormData();
  formData.append("file", file);
  const { data } = await apiClient.post<MediaUploadResponse>(
    "/api/v1/media/images",
    formData,
    { timeout: 60_000 },
  );
  return data;
}

import { useMutation } from "@tanstack/react-query";

import { uploadImage } from "@/lib/api/media";
import type { ApiError } from "@/lib/api/error";
import { convertImageToWebP } from "@/lib/media/convert-to-webp";
import type { MediaUploadResponse } from "@/types/api/media";

export function useUploadImage() {
  return useMutation<MediaUploadResponse, ApiError | Error, File>({
    mutationFn: async (file) => {
      const processed = await convertImageToWebP(file);
      return uploadImage(processed);
    },
  });
}

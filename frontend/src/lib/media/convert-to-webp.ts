export const MAX_IMAGE_BYTES = 5 * 1024 * 1024;
export const MAX_RAW_IMAGE_BYTES = 20 * 1024 * 1024;

const MAX_DIMENSION_PX = 2048;
const WEBP_QUALITIES = [0.85, 0.7, 0.55, 0.4];
const ALLOWED_MIME_TYPES = new Set([
  "image/png",
  "image/jpeg",
  "image/webp",
]);
const ALLOWED_EXTENSION_RE = /\.(png|jpe?g|webp)$/i;

/**
 * Checks whether a picked file is an allowed PNG, JPEG, or WebP image.
 * Allows empty `file.type` when the filename carries a supported extension
 * (common on Windows/Linux drag-and-drop or certain browsers).
 */
export function isAllowedImageFile(file: File): boolean {
  if (ALLOWED_MIME_TYPES.has(file.type)) {
    return true;
  }
  return file.type === "" && ALLOWED_EXTENSION_RE.test(file.name);
}

function isWebPFile(file: File): boolean {
  return (
    file.type === "image/webp" ||
    (file.type === "" && /\.webp$/i.test(file.name))
  );
}

/**
 * Converts PNG/JPEG images to WebP client-side (capped at 2048px on the longest side)
 * with progressive quality step-down so uploads use less storage and load faster.
 * Existing WebP files pass through untouched when they already fit under 5 MiB.
 */
export async function convertImageToWebP(file: File): Promise<File> {
  if (!isAllowedImageFile(file)) {
    throw new Error("Choose a PNG, JPEG, or WebP image");
  }

  if (file.size > MAX_RAW_IMAGE_BYTES) {
    throw new Error("Selected image must be 20 MB or smaller before compression");
  }

  if (isWebPFile(file) && file.size <= MAX_IMAGE_BYTES) {
    return file;
  }

  const bitmap = await loadImageBitmap(file);
  try {
    const scale = Math.min(
      1,
      MAX_DIMENSION_PX / Math.max(bitmap.width, bitmap.height),
    );
    const width = Math.max(1, Math.round(bitmap.width * scale));
    const height = Math.max(1, Math.round(bitmap.height * scale));

    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      if (file.size <= MAX_IMAGE_BYTES) return file;
      throw new Error("Unable to process image in this browser");
    }

    ctx.drawImage(bitmap, 0, 0, width, height);

    let compressed: Blob | null = null;
    for (const quality of WEBP_QUALITIES) {
      const blob = await new Promise<Blob | null>((resolve) =>
        canvas.toBlob(resolve, "image/webp", quality),
      );

      if (!blob || blob.type !== "image/webp") {
        if (file.size <= MAX_IMAGE_BYTES) return file;
        throw new Error("Unable to convert image to WebP in this browser");
      }

      compressed = blob;
      if (blob.size <= MAX_IMAGE_BYTES) {
        break;
      }
    }

    if (!compressed || compressed.size > MAX_IMAGE_BYTES) {
      throw new Error("Image must be 5 MB or smaller after compression");
    }

    const baseName = file.name.replace(/\.[^.]+$/, "") || "image";
    return new File([compressed], `${baseName}.webp`, { type: "image/webp" });
  } finally {
    bitmap.close();
  }
}

async function loadImageBitmap(file: File): Promise<ImageBitmap> {
  try {
    return await createImageBitmap(file);
  } catch {
    throw new Error("Unable to read the selected image file");
  }
}

"use client";

import { useEffect, useRef, useState } from "react";
import { ImagePlus, Loader2, Trash2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { useUploadImage } from "@/hooks/mutations/use-upload-image";
import {
  isAllowedImageFile,
  MAX_RAW_IMAGE_BYTES,
} from "@/lib/media/convert-to-webp";
import { safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";

interface ImageUploadFieldProps {
  id: string;
  label: string;
  hint?: string;
  value: string;
  onChange: (url: string) => void;
  /** When provided, picking a file stages it locally instead of uploading immediately. */
  onFileSelect?: (file: File | null) => void;
  /** Locally staged file preview when using deferred upload (`onFileSelect`). */
  stagedFile?: File | null;
  disabled?: boolean;
  error?: string;
  previewAspect?: "square" | "wide";
}

export function ImageUploadField({
  id,
  label,
  hint,
  value,
  onChange,
  onFileSelect,
  stagedFile = null,
  disabled = false,
  error,
  previewAspect = "wide",
}: ImageUploadFieldProps) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const uploadMutation = useUploadImage();
  const [localError, setLocalError] = useState<string | null>(null);
  const [confirmRemove, setConfirmRemove] = useState(false);
  const [previewState, setPreviewState] = useState<{
    file: File;
    url: string;
  } | null>(null);

  useEffect(() => {
    if (!stagedFile) {
      return;
    }
    const url = URL.createObjectURL(stagedFile);
    const frame = window.requestAnimationFrame(() =>
      setPreviewState({ file: stagedFile, url }),
    );
    return () => {
      window.cancelAnimationFrame(frame);
      URL.revokeObjectURL(url);
    };
  }, [stagedFile]);

  const stagedPreview =
    stagedFile && previewState?.file === stagedFile ? previewState.url : null;
  const safePreview = stagedPreview ?? safeExternalUrl(value);

  const handleFile = async (file: File | undefined) => {
    if (!file) return;
    setLocalError(null);
    if (!isAllowedImageFile(file)) {
      setLocalError("Only PNG, JPEG, or WebP images are supported");
      if (inputRef.current) inputRef.current.value = "";
      return;
    }
    if (file.size > MAX_RAW_IMAGE_BYTES) {
      setLocalError("Image must be 20 MB or smaller before compression");
      if (inputRef.current) inputRef.current.value = "";
      return;
    }

    if (onFileSelect) {
      onFileSelect(file);
      if (inputRef.current) inputRef.current.value = "";
      return;
    }

    try {
      const result = await uploadMutation.mutateAsync(file);
      onChange(result.url);
    } catch (err) {
      setLocalError(
        err instanceof Error ? err.message : "Image upload failed",
      );
    } finally {
      if (inputRef.current) inputRef.current.value = "";
    }
  };

  const openPicker = () => {
    if (!disabled && !uploadMutation.isPending) {
      inputRef.current?.click();
    }
  };

  const displayError = localError ?? error;
  const uploading = uploadMutation.isPending;

  return (
    <div className="space-y-2">
      <Label htmlFor={id} className="text-sm font-medium text-foreground">
        {label}
      </Label>

      <input
        id={id}
        ref={inputRef}
        type="file"
        accept="image/png,image/jpeg,image/webp"
        className="sr-only"
        disabled={disabled || uploading}
        onChange={(e) => void handleFile(e.target.files?.[0])}
      />

      <div className="flex flex-wrap items-center gap-4">
        <button
          type="button"
          onClick={openPicker}
          disabled={disabled || uploading}
          aria-label={safePreview ? `Replace ${label}` : `Upload ${label}`}
          className={cn(
            "relative shrink-0 overflow-hidden rounded-xl border transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50",
            previewAspect === "square" ? "size-16" : "h-20 w-36",
            safePreview
              ? "border-border bg-card hover:border-foreground/40"
              : "flex items-center justify-center border-dashed border-border bg-card text-muted-foreground hover:border-foreground/40 hover:text-foreground",
          )}
        >
          {safePreview ? (
            /* eslint-disable-next-line @next/next/no-img-element */
            <img
              src={safePreview}
              alt={label}
              referrerPolicy="no-referrer"
              className="size-full object-cover"
            />
          ) : (
            <ImagePlus className="size-5" strokeWidth={1.5} aria-hidden="true" />
          )}
        </button>

        <div className="min-w-0 space-y-2">
          <div className="flex flex-wrap items-center gap-2.5">
            <Button
              type="button"
              variant="outline"
              disabled={disabled || uploading}
              aria-busy={uploading}
              onClick={openPicker}
            >
              {uploading ? (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              ) : (
                <ImagePlus
                  className="size-4"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>{safePreview ? "Replace" : "Upload image"}</span>
            </Button>

            {(value || stagedFile) && !disabled && (
              <Button
                type="button"
                variant="outline"
                disabled={uploading}
                onClick={() => setConfirmRemove(true)}
                className="text-muted-foreground hover:border-destructive/60 hover:text-destructive"
              >
                <Trash2
                  className="size-4"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
                <span>Remove</span>
              </Button>
            )}
          </div>

          <p className="text-xs text-muted-foreground">
            {hint
              ? `${hint} · PNG, JPEG, or WebP · Max 5 MB after compression`
              : "PNG, JPEG, or WebP · Max 5 MB after compression"}
          </p>
        </div>
      </div>

      {displayError && (
        <p role="alert" className="text-xs text-destructive">
          {displayError}
        </p>
      )}

      <Dialog open={confirmRemove} onOpenChange={setConfirmRemove}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Remove {label.toLowerCase()}?</DialogTitle>
            <DialogDescription>
              This removes the current {label.toLowerCase()} from this form. Save your changes afterward to apply it.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              onClick={() => setConfirmRemove(false)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              onClick={() => {
                setLocalError(null);
                if (onFileSelect) onFileSelect(null);
                onChange("");
                setConfirmRemove(false);
              }}
            >
              Remove
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

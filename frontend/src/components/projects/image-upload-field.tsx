"use client";

import { useRef, useState } from "react";
import { ImagePlus, Loader2, Trash2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useUploadImage } from "@/hooks/mutations/use-upload-image";
import { safeExternalUrl } from "@/lib/url";

interface ImageUploadFieldProps {
  id: string;
  label: string;
  hint?: string;
  value: string;
  onChange: (url: string) => void;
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
  disabled = false,
  error,
  previewAspect = "wide",
}: ImageUploadFieldProps) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const uploadMutation = useUploadImage();
  const [localError, setLocalError] = useState<string | null>(null);
  const safePreview = safeExternalUrl(value);

  const handleFile = async (file: File | undefined) => {
    if (!file) return;
    setLocalError(null);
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

  const displayError = localError ?? error;
  const uploading = uploadMutation.isPending;

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between gap-2">
        <Label htmlFor={id} className="text-sm font-medium text-foreground">
          {label}
        </Label>
        {value && !disabled && (
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onClick={() => {
              setLocalError(null);
              onChange("");
            }}
            className="h-7 px-2 text-xs text-muted-foreground hover:text-destructive"
          >
            <Trash2 className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
            <span>Clear</span>
          </Button>
        )}
      </div>

      <div className="flex flex-col gap-3 sm:flex-row sm:items-start">
        {safePreview ? (
          <div
            className={
              previewAspect === "square"
                ? "size-20 shrink-0 overflow-hidden rounded-sm border border-border bg-card"
                : "h-24 w-40 shrink-0 overflow-hidden rounded-sm border border-border bg-card"
            }
          >
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              src={safePreview}
              alt={label}
              referrerPolicy="no-referrer"
              className="size-full object-cover"
            />
          </div>
        ) : (
          <div
            className={
              previewAspect === "square"
                ? "flex size-20 shrink-0 items-center justify-center rounded-sm border border-dashed border-border bg-card text-muted-foreground"
                : "flex h-24 w-40 shrink-0 items-center justify-center rounded-sm border border-dashed border-border bg-card text-muted-foreground"
            }
            aria-hidden="true"
          >
            <ImagePlus className="size-5" strokeWidth={1.5} />
          </div>
        )}

        <div className="min-w-0 flex-1 space-y-2">
          <div className="flex flex-wrap items-center gap-2">
            <input
              ref={inputRef}
              type="file"
              accept="image/png,image/jpeg,image/webp"
              className="sr-only"
              disabled={disabled || uploading}
              onChange={(e) => void handleFile(e.target.files?.[0])}
            />
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={disabled || uploading}
              aria-busy={uploading}
              onClick={() => inputRef.current?.click()}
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
              <span>Upload image</span>
            </Button>
            <span className="text-xs text-muted-foreground">
              PNG, JPEG, or WebP (max 5 MB)
            </span>
          </div>

          <Input
            id={id}
            type="url"
            value={value}
            disabled={disabled || uploading}
            aria-invalid={Boolean(displayError)}
            placeholder="https://..."
            onChange={(e) => {
              setLocalError(null);
              onChange(e.target.value);
            }}
          />

          {hint && !displayError && (
            <p className="text-xs text-muted-foreground">{hint}</p>
          )}
          {displayError && (
            <p role="alert" className="text-xs text-destructive">
              {displayError}
            </p>
          )}
        </div>
      </div>
    </div>
  );
}

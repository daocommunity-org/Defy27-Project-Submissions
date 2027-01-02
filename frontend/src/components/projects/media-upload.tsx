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
import { Skeleton } from "@/components/ui/skeleton";
import { useUploadImage } from "@/hooks/mutations/use-upload-image";
import {
  isAllowedImageFile,
  MAX_RAW_IMAGE_BYTES,
} from "@/lib/media/convert-to-webp";
import { safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";

interface MediaUploadProps {
  label: string;
  hint?: string;
  value?: string;
  stagedFile?: File | null;
  disabled: boolean;
  error?: string;
  square?: boolean;
  compact?: boolean;
  onUpload?: (url: string) => void;
  onStage?: (file: File) => void;
  onRemove?: () => void;
  onBusy: (busy: boolean) => void;
}

export function MediaUpload({
  label,
  hint,
  value,
  stagedFile = null,
  disabled,
  error,
  square,
  compact,
  onUpload,
  onStage,
  onRemove,
  onBusy,
}: MediaUploadProps) {
  const picker = useRef<HTMLInputElement>(null);
  const upload = useUploadImage();
  const [confirm, setConfirm] = useState(false);
  const [loaded, setLoaded] = useState<string | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);
  const [blobPreview, setBlobPreview] = useState<{
    file: File;
    url: string;
  } | null>(null);

  useEffect(() => {
    if (!stagedFile) return;
    const url = URL.createObjectURL(stagedFile);
    const frame = window.requestAnimationFrame(() =>
      setBlobPreview({ file: stagedFile, url }),
    );
    return () => {
      window.cancelAnimationFrame(frame);
      URL.revokeObjectURL(url);
    };
  }, [stagedFile]);

  const stagedUrl =
    stagedFile && blobPreview?.file === stagedFile ? blobPreview.url : null;
  const preview = stagedUrl ?? safeExternalUrl(value);
  const action = value || stagedFile ? "Replace" : "Upload";
  const adding = value === undefined && !stagedFile;
  const busy = upload.isPending;
  const unavailable = !!preview && failed === preview;
  const message = localError ?? upload.error?.message ?? error;
  const select = async (file?: File) => {
    if (!file || disabled || busy) return;
    setLocalError(null);
    if (!isAllowedImageFile(file)) {
      setLocalError("Choose a PNG, JPEG, or WebP image");
      return;
    }
    if (file.size > MAX_RAW_IMAGE_BYTES) {
      setLocalError("Image must be 20 MB or smaller before compression");
      return;
    }
    if (onStage) {
      setFailed(null);
      onStage(file);
      return;
    }
    if (!onUpload) return;
    onBusy(true);
    try {
      const result = await upload.mutateAsync(file);
      setFailed(null);
      onUpload(result.url);
    } catch {
      // The mutation exposes the error next to this picker.
    } finally {
      onBusy(false);
    }
  };
  return (
    <div className="min-w-0 space-y-2">
      <div
        className={cn(
          "flex min-h-6 items-center justify-between gap-2 text-sm font-medium",
          compact && "sr-only",
        )}
      >
        {!adding && label}
        {hint && (
          <span className="text-xs font-normal text-muted-foreground">
            {hint}
          </span>
        )}
      </div>
      <input
        ref={picker}
        type="file"
        hidden
        accept="image/png,image/jpeg,image/webp"
        disabled={disabled || busy}
        aria-label={`Choose ${label.toLowerCase()}`}
        onChange={(e) => {
          const file = e.currentTarget.files?.[0];
          e.currentTarget.value = "";
          void select(file);
        }}
      />
      <div
        className={cn(
          "relative overflow-hidden rounded-xl border bg-card",
          compact ? "h-24" : square ? "aspect-square" : "aspect-video",
          !value && "border-dashed border-foreground/25",
        )}
      >
        {preview && !unavailable && (
          <>
            {loaded !== preview && (
              <Skeleton className="absolute inset-0 size-full bg-foreground/10" />
            )}
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              alt={label}
              src={preview}
              referrerPolicy="no-referrer"
              onLoad={() => setLoaded(preview)}
              onError={() => setFailed(preview)}
              className={cn(
                "absolute inset-0 size-full",
                square ? "object-contain" : "object-cover",
              )}
            />
          </>
        )}
        {unavailable && (
          <span
            role="alert"
            className="absolute inset-x-2 top-3 text-center text-xs text-muted-foreground"
          >
            Preview unavailable
          </span>
        )}
        {busy && (
          <Skeleton className="absolute inset-0 size-full bg-foreground/10" />
        )}
        <div
          className={cn(
            "absolute flex items-center justify-center gap-1.5",
            value ? "inset-x-1 bottom-2" : "inset-0",
          )}
        >
          <Button
            type="button"
            size="sm"
            variant={value ? "outline" : "ghost"}
            className={cn(
              "rounded-lg! px-2!",
              value
                ? "bg-background!"
                : "h-full! w-full flex-col gap-2 hover:bg-foreground/5",
            )}
            aria-label={adding ? label : `${action} ${label.toLowerCase()}`}
            aria-busy={busy}
            disabled={disabled || busy}
            onClick={() => picker.current?.click()}
          >
            {busy ? (
              <Loader2 aria-hidden className="animate-spin" strokeWidth={1.5} />
            ) : (
              !value && <ImagePlus aria-hidden strokeWidth={1.5} />
            )}
            {adding ? label : action}
          </Button>
          {value && onRemove && (
            <Button
              type="button"
              variant="outline"
              size="icon-sm"
              className="size-8 rounded-lg bg-background! hover:text-destructive"
              aria-label={`Remove ${label.toLowerCase()}`}
              disabled={disabled || busy}
              onClick={() => setConfirm(true)}
            >
              <Trash2 aria-hidden strokeWidth={1.5} />
            </Button>
          )}
        </div>
      </div>
      {message && (
        <p role="alert" className="text-xs text-destructive">
          {message}
        </p>
      )}
      <Dialog open={confirm} onOpenChange={setConfirm}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Remove {label.toLowerCase()}?</DialogTitle>
            <DialogDescription>
              This removes the image and any caption from your draft.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setConfirm(false)}>
              Cancel
            </Button>
            <Button
              variant="destructive"
              disabled={disabled || busy || !onRemove}
              onClick={() => {
                setConfirm(false);
                upload.reset();
                onRemove?.();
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

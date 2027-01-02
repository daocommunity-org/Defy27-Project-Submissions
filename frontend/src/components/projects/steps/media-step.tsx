"use client";

import { MediaUpload } from "@/components/projects/media-upload";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import type { ProjectDraftState } from "@/components/projects/draft-state";

interface MediaStepProps {
  draft: ProjectDraftState;
  stagedLogo: File | null;
  stagedCover: File | null;
  stagedGallery: (File | null)[];
  onChange: (
    patch:
      | Partial<ProjectDraftState>
      | ((prev: ProjectDraftState) => Partial<ProjectDraftState>),
  ) => void;
  onStageLogo: (file: File | null) => void;
  onStageCover: (file: File | null) => void;
  onStageGallery: (index: number, file: File) => void;
  onAddGallery: (file: File) => void;
  onRemoveGallery: (index: number) => void;
  disabled: boolean;
  uploading: boolean;
  onBusy: (busy: boolean) => void;
  fieldError: (path: string) => string | undefined;
}

export function MediaStep({
  draft,
  stagedLogo,
  stagedCover,
  stagedGallery,
  onChange,
  onStageLogo,
  onStageCover,
  onStageGallery,
  onAddGallery,
  onRemoveGallery,
  disabled,
  uploading,
  onBusy,
  fieldError,
}: MediaStepProps) {
  const { galleryImages } = draft;
  const common = { disabled: disabled || uploading, onBusy };
  const updateImage = (
    index: number,
    patch: { url?: string; caption?: string },
  ) =>
    onChange((prev) => ({
      galleryImages: prev.galleryImages.map((image, i) =>
        index === i ? { ...image, ...patch } : image,
      ),
    }));
  return (
    <div className="@container space-y-6">
      <header className="space-y-1">
        <h2 className="text-lg font-medium">Media and video</h2>
        <p className="text-sm text-muted-foreground">
          PNG, JPEG or WebP · Up to 20 MB per image · Uploaded when you save
        </p>
      </header>
      <div className="grid items-start gap-5 @sm:grid-cols-[9fr_16fr]">
        <div className="max-w-56 @sm:max-w-none">
          <MediaUpload
            {...common}
            label="Project logo"
            hint="1:1"
            square
            value={draft.logoUrl}
            stagedFile={stagedLogo}
            error={fieldError("logoUrl")}
            onStage={(file) => onStageLogo(file)}
            onRemove={() => {
              onStageLogo(null);
              onChange({ logoUrl: "" });
            }}
          />
        </div>
        <MediaUpload
          {...common}
          label="Cover image"
          hint="16:9"
          value={draft.coverImageUrl}
          stagedFile={stagedCover}
          error={fieldError("coverImageUrl")}
          onStage={(file) => onStageCover(file)}
          onRemove={() => {
            onStageCover(null);
            onChange({ coverImageUrl: "" });
          }}
        />
      </div>
      <div className="space-y-2">
        <Label htmlFor="project-demo-video-url">
          YouTube demo{" "}
          <span className="font-normal text-muted-foreground">
            Public or unlisted
          </span>
        </Label>
        <Input
          id="project-demo-video-url"
          type="url"
          maxLength={2048}
          value={draft.demoVideoUrl}
          disabled={disabled}
          aria-invalid={!!fieldError("demoVideoUrl")}
          placeholder="https://youtu.be/…"
          onChange={(e) => onChange({ demoVideoUrl: e.target.value })}
        />
        {fieldError("demoVideoUrl") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("demoVideoUrl")}
          </p>
        )}
      </div>
      <section className="space-y-4 border-t border-border pt-5">
        <div className="flex items-center justify-between gap-2">
          <h3 className="text-sm font-medium">
            Screenshots{" "}
            <span className="font-normal text-muted-foreground">
              (minimum 3 required)
            </span>
          </h3>
          <span className="font-mono text-xs tabular-nums text-muted-foreground">
            {galleryImages.length}/6
          </span>
        </div>
        {!galleryImages.length && disabled && (
          <p className="text-sm text-muted-foreground">No screenshots</p>
        )}
        {fieldError("galleryImages") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("galleryImages")}
          </p>
        )}
        <div
          className={
            galleryImages.length
              ? "grid gap-5 @sm:grid-cols-2 @2xl:grid-cols-3"
              : undefined
          }
        >
          {galleryImages.map((image, i) => {
            const error = fieldError(`galleryImages[${i}].caption`);
            return (
              <div key={i} className="min-w-0 space-y-2">
                <MediaUpload
                  {...common}
                  label={`Screenshot ${i + 1}`}
                  value={image.url}
                  stagedFile={stagedGallery[i] ?? null}
                  onStage={(file) => onStageGallery(i, file)}
                  error={fieldError(`galleryImages[${i}].url`)}
                  onRemove={() => onRemoveGallery(i)}
                />
                <Input
                  aria-label={`Caption for screenshot ${i + 1}`}
                  placeholder="Caption (optional)"
                  maxLength={200}
                  disabled={disabled}
                  value={image.caption ?? ""}
                  aria-invalid={!!error}
                  onChange={(e) => updateImage(i, { caption: e.target.value })}
                />
                {error && (
                  <p role="alert" className="text-xs text-destructive">
                    {error}
                  </p>
                )}
              </div>
            );
          })}
          {!disabled && galleryImages.length < 6 && (
            <MediaUpload
              {...common}
              label="Add screenshot"
              compact={!galleryImages.length}
              onStage={(file) => onAddGallery(file)}
            />
          )}
        </div>
      </section>
    </div>
  );
}

"use client";

import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";

import { ImageUploadField } from "@/components/projects/image-upload-field";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import type { ProjectDraftState } from "@/components/projects/draft-state";

interface MediaStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

const MAX_GALLERY_IMAGES = 6;

export function MediaStep({
  draft,
  onChange,
  disabled,
  fieldError,
}: MediaStepProps) {
  const [removeIdx, setRemoveIdx] = useState<number | null>(null);

  const updateGalleryItem = (
    idx: number,
    patch: { url?: string; caption?: string },
  ) => {
    const next = draft.galleryImages.map((item, i) =>
      i === idx ? { ...item, ...patch } : item,
    );
    onChange({ galleryImages: next });
  };

  const addGallerySlot = () => {
    if (draft.galleryImages.length >= MAX_GALLERY_IMAGES) return;
    onChange({
      galleryImages: [...draft.galleryImages, { url: "", caption: "" }],
    });
  };

  const removeGalleryItem = (idx: number) => {
    onChange({
      galleryImages: draft.galleryImages.filter((_, i) => i !== idx),
    });
  };

  const requestRemoveGalleryItem = (idx: number) => {
    const item = draft.galleryImages[idx];
    const hasContent =
      Boolean(item?.url.trim()) || Boolean(item?.caption?.trim());
    if (hasContent) {
      setRemoveIdx(idx);
    } else {
      removeGalleryItem(idx);
    }
  };

  return (
    <div className="space-y-8">
      <div className="space-y-1">
        <h2 className="text-lg font-medium text-foreground">Media and video</h2>
        <p className="text-sm text-muted-foreground">
          Upload your logo, cover image, and product screenshots, then link a YouTube demo video
        </p>
      </div>

      <div className="space-y-6">
        <ImageUploadField
          id="project-logo-url"
          label="Project logo"
          value={draft.logoUrl}
          onChange={(url) => onChange({ logoUrl: url })}
          disabled={disabled}
          error={fieldError("logoUrl")}
          previewAspect="square"
          hint="Square mark works best on cards and showcase listings"
        />

        <ImageUploadField
          id="project-cover-url"
          label="Cover image"
          value={draft.coverImageUrl}
          onChange={(url) => onChange({ coverImageUrl: url })}
          disabled={disabled}
          error={fieldError("coverImageUrl")}
          previewAspect="wide"
          hint="16:9 banner shown at the top of your submission page"
        />
      </div>

      <section className="space-y-4 border-t border-border pt-6">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="text-sm font-medium text-foreground">
              Gallery screenshots
            </h3>
            <p className="text-xs text-muted-foreground">
              Add 1 to {MAX_GALLERY_IMAGES} screenshots with optional captions
            </p>
          </div>
          {!disabled && draft.galleryImages.length < MAX_GALLERY_IMAGES && (
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={addGallerySlot}
            >
              <Plus className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Add screenshot</span>
            </Button>
          )}
        </div>

        {fieldError("galleryImages") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("galleryImages")}
          </p>
        )}

        {draft.galleryImages.length === 0 ? (
          <div className="rounded-sm border border-dashed border-border bg-card p-6 text-center text-sm text-muted-foreground">
            No screenshots added yet
          </div>
        ) : (
          <div className="divide-y divide-border border-t border-border">
            {draft.galleryImages.map((img, idx) => (
              <div key={idx} className="space-y-4 py-5">
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs text-muted-foreground tabular-nums">
                    Screenshot {idx + 1}
                  </span>
                  {!disabled && (
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => requestRemoveGalleryItem(idx)}
                      className="text-muted-foreground hover:text-destructive"
                    >
                      <Trash2
                        className="size-3.5"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                      <span>Remove</span>
                    </Button>
                  )}
                </div>

                <ImageUploadField
                  id={`gallery-url-${idx}`}
                  label="Image"
                  value={img.url}
                  onChange={(url) => updateGalleryItem(idx, { url })}
                  disabled={disabled}
                  error={fieldError(`galleryImages[${idx}].url`)}
                />

                <div className="space-y-1.5">
                  <Label htmlFor={`gallery-caption-${idx}`} className="text-xs text-muted-foreground">
                    Caption (optional)
                  </Label>
                  <Input
                    id={`gallery-caption-${idx}`}
                    maxLength={200}
                    disabled={disabled}
                    value={img.caption ?? ""}
                    aria-invalid={Boolean(
                      fieldError(`galleryImages[${idx}].caption`),
                    )}
                    placeholder="What this screen shows"
                    onChange={(e) =>
                      updateGalleryItem(idx, { caption: e.target.value })
                    }
                  />
                  {fieldError(`galleryImages[${idx}].caption`) && (
                    <p role="alert" className="text-xs text-destructive">
                      {fieldError(`galleryImages[${idx}].caption`)}
                    </p>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="space-y-2 border-t border-border pt-6">
        <Label htmlFor="project-demo-video-url">YouTube demo video URL</Label>
        <Input
          id="project-demo-video-url"
          type="url"
          maxLength={2048}
          disabled={disabled}
          value={draft.demoVideoUrl}
          aria-invalid={Boolean(fieldError("demoVideoUrl"))}
          placeholder="https://www.youtube.com/watch?v=..."
          onChange={(e) => onChange({ demoVideoUrl: e.target.value })}
        />
        <p className="text-xs text-muted-foreground">
          Paste a public or unlisted YouTube link (watch, youtu.be, or shorts)
        </p>
        {fieldError("demoVideoUrl") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("demoVideoUrl")}
          </p>
        )}
      </section>

      <Dialog
        open={removeIdx !== null}
        onOpenChange={(open) => {
          if (!open) setRemoveIdx(null);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Remove screenshot?</DialogTitle>
            <DialogDescription>
              This removes the screenshot and its caption from your draft. Save your draft afterward to apply it.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              onClick={() => setRemoveIdx(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              onClick={() => {
                if (removeIdx !== null) removeGalleryItem(removeIdx);
                setRemoveIdx(null);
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

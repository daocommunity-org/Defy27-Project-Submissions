"use client";

import { useState } from "react";
import { ChevronLeft, ChevronRight, Maximize2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { safeExternalUrl } from "@/lib/url";
import type { GalleryImageDto } from "@/types/api/projects";

export function ReviewGallery({
  cover,
  images,
  name,
}: {
  cover: string | null;
  images: GalleryImageDto[];
  name: string;
}) {
  const [selected, setSelected] = useState(0);
  const [failed, setFailed] = useState<string[]>([]);
  const slides = [{ url: cover, caption: name + " cover" }, ...images].flatMap(
    ({ url, caption }, index) => {
      const src = safeExternalUrl(url);
      return src && !failed.includes(src)
        ? [{ src, caption: caption?.trim() || name + " screenshot " + index }]
        : [];
    },
  );
  const index = Math.min(selected, slides.length - 1);
  const slide = slides[index];
  if (!slide) return null;

  const move = (by: number) =>
    setSelected((index + by + slides.length) % slides.length);

  const markFailed = (src: string) =>
    setFailed((prev) => (prev.includes(src) ? prev : [...prev, src]));

  const controls = (
    <div className="flex min-w-0 items-center gap-2">
      <span
        className="min-w-0 flex-1 truncate text-xs text-muted-foreground"
        aria-live="polite"
      >
        {slide.caption}
      </span>
      {slides.length > 1 && (
        <div className="flex shrink-0 items-center gap-1.5">
          <Button
            type="button"
            variant="outline"
            size="icon"
            className="size-8 rounded-full"
            onClick={() => move(-1)}
            aria-label="Previous image"
          >
            <ChevronLeft className="size-4" strokeWidth={1.5} aria-hidden="true" />
          </Button>
          <span className="min-w-9 text-center font-mono text-xs text-muted-foreground tabular-nums">
            {index + 1}/{slides.length}
          </span>
          <Button
            type="button"
            variant="outline"
            size="icon"
            className="size-8 rounded-full"
            onClick={() => move(1)}
            aria-label="Next image"
          >
            <ChevronRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
          </Button>
        </div>
      )}
    </div>
  );

  return (
    <figure className="review-gallery">
      <Dialog>
        <DialogTrigger
          className="group relative block aspect-[16/7] w-full overflow-hidden rounded-2xl bg-card focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          aria-label="Expand project image"
        >
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img
            src={slide.src}
            alt={slide.caption}
            referrerPolicy="no-referrer"
            className="size-full object-cover"
            onError={() => markFailed(slide.src)}
          />
          <span className="glass-surface absolute right-3 bottom-3 grid size-9 place-items-center rounded-full text-foreground transition-colors group-hover:text-primary">
            <Maximize2 className="size-4" strokeWidth={1.5} aria-hidden="true" />
          </span>
        </DialogTrigger>
        <DialogContent
          className="review-lightbox"
          onKeyDown={(e) => {
            if (e.key === "ArrowLeft") move(-1);
            if (e.key === "ArrowRight") move(1);
          }}
        >
          <DialogTitle className="sr-only">{name} gallery</DialogTitle>
          <div className="min-h-0">
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              src={slide.src}
              alt={slide.caption}
              referrerPolicy="no-referrer"
              className="size-full object-contain"
              onError={() => markFailed(slide.src)}
            />
          </div>
          {controls}
        </DialogContent>
      </Dialog>
      <figcaption className="mt-2.5">{controls}</figcaption>
    </figure>
  );
}

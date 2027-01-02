import { useState } from "react";
import { ChevronLeft, ChevronRight, Maximize2 } from "lucide-react";
import {
  Dialog,
  DialogContent,
  DialogTitle,
  DialogTrigger,
  DialogDescription,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import type { GalleryImageDto } from "@/types/api/projects";
import { safeExternalUrl } from "@/lib/url";
import styles from "./showcase-detail.module.css";

export function ShowcaseGallery({
  images,
  cover,
  name,
}: {
  images: GalleryImageDto[];
  cover: string | null;
  name: string;
}) {
  const [selected, setSelected] = useState(0);
  const [failed, setFailed] = useState<string[]>([]);
  const slides = images.flatMap((image, id) => {
    const src = safeExternalUrl(image.url);
    if (
      !src ||
      src.split("#")[0] === cover?.split("#")[0] ||
      failed.includes(src)
    )
      return [];
    return [{ id, src, caption: image.caption?.trim() }];
  });
  if (!slides.length) return null;
  const index = Math.max(
    0,
    slides.findIndex((slide) => slide.id === selected),
  );
  const active = slides[index];
  const move = (delta: number) =>
    setSelected(slides[(index + delta + slides.length) % slides.length].id);
  const fail = (src: string) =>
    setFailed((previous) =>
      previous.includes(src) ? previous : [...previous, src],
    );
  return (
    <section>
      <h2>Screenshots</h2>
      <Dialog>
        <div className={styles.gallery}>
          {slides.map(({ id, src, caption }, i) => (
            <figure key={id}>
              <DialogTrigger
                className={styles.thumbnail}
                aria-label={`Enlarge ${caption || "screenshot " + (i + 1)}`}
                onClick={() => setSelected(id)}
              >
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img
                  loading="lazy"
                  referrerPolicy="no-referrer"
                  src={src}
                  alt={caption || `${name} screenshot ${i + 1}`}
                  onError={() => fail(src)}
                />
                <span aria-hidden>
                  <Maximize2 className="size-4" />
                </span>
              </DialogTrigger>
              {caption && <figcaption>{caption}</figcaption>}
            </figure>
          ))}
        </div>
        <DialogContent
          className={styles.viewer}
          onKeyDown={(e) => {
            if (e.key === "ArrowLeft") move(-1);
            if (e.key === "ArrowRight") move(1);
          }}
        >
          <DialogTitle className="sr-only">{name} screenshots</DialogTitle>
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img
            className="size-full min-h-0 object-contain"
            referrerPolicy="no-referrer"
            src={active.src}
            alt={active.caption || `Screenshot ${index + 1}`}
            onError={() => fail(active.src)}
          />
          <div className="flex min-w-0 items-center gap-4">
            <DialogDescription
              aria-live="polite"
              className="max-h-[18dvh] min-w-0 flex-1 overflow-y-auto [overflow-wrap:anywhere]"
            >
              {active.caption || `Screenshot ${index + 1}`}
            </DialogDescription>
            {slides.length > 1 && (
              <div className="flex items-center gap-3">
                <Button
                  variant="outline"
                  size="icon"
                  aria-label="Previous screenshot"
                  onClick={() => move(-1)}
                >
                  <ChevronLeft />
                </Button>
                <span className="text-sm tabular-nums">
                  {index + 1} / {slides.length}
                </span>
                <Button
                  variant="outline"
                  size="icon"
                  aria-label="Next screenshot"
                  onClick={() => move(1)}
                >
                  <ChevronRight />
                </Button>
              </div>
            )}
          </div>
        </DialogContent>
      </Dialog>
    </section>
  );
}

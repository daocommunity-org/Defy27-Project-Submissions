"use client";

import { useState } from "react";
import { ExternalLink, Play } from "lucide-react";

import { safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";

const VIDEO_ID_RE = /^[A-Za-z0-9_-]{11}$/;
const YOUTUBE_HOSTS = new Set([
  "youtube.com",
  "www.youtube.com",
  "m.youtube.com",
  "youtube-nocookie.com",
  "www.youtube-nocookie.com",
]);

/**
 * Extracts a validated 11-character YouTube video ID from standard watch,
 * youtu.be, shorts, or embed URLs. Returns null for any untrusted host or path.
 */
export function extractYouTubeVideoId(raw: string | null | undefined): string | null {
  const safe = safeExternalUrl(raw);
  if (!safe) return null;

  let parsed: URL;
  try {
    parsed = new URL(safe);
  } catch {
    return null;
  }

  const host = parsed.hostname.toLowerCase();
  if (host === "youtu.be") {
    const id = parsed.pathname.split("/").filter(Boolean)[0];
    return id && VIDEO_ID_RE.test(id) ? id : null;
  }

  if (!YOUTUBE_HOSTS.has(host)) return null;

  const queryId = parsed.searchParams.get("v");
  if (queryId && VIDEO_ID_RE.test(queryId)) {
    return queryId;
  }

  const segments = parsed.pathname.split("/").filter(Boolean);
  if (
    segments.length >= 2 &&
    (segments[0] === "shorts" || segments[0] === "embed" || segments[0] === "live") &&
    VIDEO_ID_RE.test(segments[1])
  ) {
    return segments[1];
  }

  return null;
}

/**
 * Click-to-load YouTube embed using youtube-nocookie.com so third-party player
 * scripts do not load until the viewer clicks play. Thumbnail previews are
 * requested from i.ytimg.com with referrerPolicy="no-referrer".
 */
function YouTubeEmbedInner({
  videoId,
  safeWatchUrl,
  title,
  fallbackImageUrl,
  className,
}: {
  videoId: string;
  safeWatchUrl: string;
  title: string;
  fallbackImageUrl?: string | null;
  className?: string;
}) {
  const [playing, setPlaying] = useState(false);
  const [thumbFailed, setThumbFailed] = useState(false);

  const embedUrl = `https://www.youtube-nocookie.com/embed/${videoId}?autoplay=1&rel=0`;
  const thumbUrl = !thumbFailed
    ? `https://i.ytimg.com/vi/${videoId}/hqdefault.jpg`
    : safeExternalUrl(fallbackImageUrl);

  return (
    <div className={cn("space-y-2.5", className)}>
      <div className="relative aspect-video w-full overflow-hidden rounded-2xl border border-border bg-card">
        {playing ? (
          <iframe
            src={embedUrl}
            title={title}
            allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
            allowFullScreen
            referrerPolicy="strict-origin-when-cross-origin"
            sandbox="allow-scripts allow-same-origin allow-presentation allow-popups allow-popups-to-escape-sandbox"
            className="absolute inset-0 size-full border-0"
          />
        ) : (
          <button
            type="button"
            onClick={() => setPlaying(true)}
            aria-label={`Play ${title}`}
            className="group relative flex size-full cursor-pointer items-center justify-center bg-background/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            {thumbUrl && (
              /* eslint-disable-next-line @next/next/no-img-element */
              <img
                src={thumbUrl}
                alt=""
                referrerPolicy="no-referrer"
                onError={() => setThumbFailed(true)}
                className="absolute inset-0 size-full object-cover opacity-80 transition-opacity group-hover:opacity-95"
              />
            )}
            <span className="absolute inset-0 bg-gradient-to-t from-background/70 via-background/20 to-transparent" />
            <span className="relative z-10 inline-flex size-16 items-center justify-center rounded-full bg-primary text-primary-foreground shadow-lg transition-transform group-hover:scale-105">
              <Play
                className="ml-0.5 size-7 fill-current"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            </span>
          </button>
        )}
      </div>

      <div className="flex justify-end">
        <a
          href={safeWatchUrl}
          target="_blank"
          rel="noopener noreferrer"
          className="inline-flex items-center gap-1.5 text-xs text-muted-foreground transition-colors hover:text-primary"
        >
          <span>Open on YouTube</span>
          <ExternalLink className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
        </a>
      </div>
    </div>
  );
}

export function YouTubeEmbed({
  url,
  title = "Demo video",
  fallbackImageUrl,
  className,
}: {
  url: string | null | undefined;
  title?: string;
  fallbackImageUrl?: string | null;
  className?: string;
}) {
  const videoId = extractYouTubeVideoId(url);
  const safeWatchUrl = safeExternalUrl(url);
  if (!videoId || !safeWatchUrl) return null;

  return (
    <YouTubeEmbedInner
      key={videoId}
      videoId={videoId}
      safeWatchUrl={safeWatchUrl}
      title={title}
      fallbackImageUrl={fallbackImageUrl}
      className={className}
    />
  );
}

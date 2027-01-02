"use client";

import { useState } from "react";
import Link from "next/link";
import { Loader2 } from "lucide-react";

import { DirectorySkeleton } from "./directory-skeleton";
import { PublicHeading } from "./public-heading";
import { Button } from "@/components/ui/button";

import { useTracks } from "@/hooks/queries/use-tracks";
import { stripMarkdown } from "@/lib/markdown";
import type { TrackKind } from "@/types/api/tracks";

type KindFilter = "ALL" | TrackKind;

const KIND_OPTIONS: { value: KindFilter; label: string }[] = [
  { value: "ALL", label: "All" },
  { value: "MAIN", label: "Main" },
  { value: "SPONSOR", label: "Sponsor" },
];

export function PublicTracksView() {
  const [kindFilter, setKindFilter] = useState<KindFilter>("ALL");
  const tracksQuery = useTracks(kindFilter === "ALL" ? undefined : kindFilter);

  return (
    <div>
      <PublicHeading
        title="Tracks & prizes"
        description="Explore main hackathon tracks and sponsor bounties"
      />

      <main className="public-width space-y-6 pt-9 pb-16">
        <div
          className="track-switch glass-surface w-fit"
          role="group"
          aria-label="Track category"
        >
          {KIND_OPTIONS.map((option) => (
            <Button
              key={option.value}
              type="button"
              variant="ghost"
              size="sm"
              aria-pressed={kindFilter === option.value}
              onClick={() => setKindFilter(option.value)}
            >
              {option.label}
            </Button>
          ))}
        </div>

        {tracksQuery.isPending && <DirectorySkeleton kind="tracks" />}

        {!tracksQuery.isPending && tracksQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {tracksQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={tracksQuery.isFetching}
              aria-busy={tracksQuery.isFetching}
              onClick={() => void tracksQuery.refetch()}
            >
              {tracksQuery.isFetching && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Retry</span>
            </Button>
          </div>
        )}

        {tracksQuery.data && (
          <>
            {tracksQuery.data.items.length === 0 ? (
              <div className="py-14 text-center text-sm text-muted-foreground">
                {kindFilter === "ALL"
                  ? "Tracks will appear here once announced"
                  : "No tracks in this category yet"}
              </div>
            ) : (
              <div className="space-y-4">
                {tracksQuery.data.items.map((track) => (
                  <div
                    key={track.id}
                    className="glass-surface public-panel flex flex-col gap-6 sm:flex-row sm:items-center sm:justify-between"
                  >
                    <div className="min-w-0 max-w-2xl space-y-3">
                      <div className="flex flex-wrap items-center gap-2.5">
                        <h2 className="text-2xl tracking-tight text-foreground">
                          <Link
                            href={`/tracks/${encodeURIComponent(track.id)}`}
                            className="transition-colors hover:text-primary"
                          >
                            {track.name}
                          </Link>
                        </h2>
                        <span className="rounded-full bg-primary/10 px-3 py-1 text-xs text-primary">
                          {track.kind === "MAIN" ? "Main" : "Sponsor"}
                        </span>
                        {track.sponsor && (
                          <Link
                            href={`/sponsors/${encodeURIComponent(track.sponsor.id)}`}
                            className="text-sm text-primary hover:underline"
                          >
                            {track.sponsor.name}
                          </Link>
                        )}
                      </div>
                      {track.description && (
                        <p className="line-clamp-2 text-sm leading-relaxed text-muted-foreground">
                          {stripMarkdown(track.description)}
                        </p>
                      )}
                    </div>

                    <div className="flex shrink-0 items-center justify-between gap-5 text-sm">
                      <span className="font-mono text-muted-foreground tabular-nums">
                        {track.prizes.length}{" "}
                        {track.prizes.length === 1 ? "prize" : "prizes"}
                      </span>
                      <Link
                        href={`/tracks/${encodeURIComponent(track.id)}`}
                        className="public-action action-glass compact-action"
                      >
                        <span>View prizes</span>
                      </Link>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </>
        )}
      </main>
    </div>
  );
}

"use client";

import { useState } from "react";
import Link from "next/link";
import { ArrowRight, Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useTracks } from "@/hooks/queries/use-tracks";
import type { TrackKind } from "@/types/api/tracks";

type KindFilter = "ALL" | TrackKind;

const KIND_OPTIONS: { value: KindFilter; label: string }[] = [
  { value: "ALL", label: "All tracks" },
  { value: "MAIN", label: "Main tracks" },
  { value: "SPONSOR", label: "Sponsor tracks" },
];

export function PublicTracksView() {
  const [kindFilter, setKindFilter] = useState<KindFilter>("ALL");
  const tracksQuery = useTracks(kindFilter === "ALL" ? undefined : kindFilter);

  return (
    <div>
      <PageHeader
        index="02"
        title="Tracks & prizes"
        description="Explore main hackathon tracks and sponsor bounties"
      />

      <main className="w-full space-y-6 px-6 py-8 sm:px-8">
        <div className="flex flex-wrap items-center gap-2">
          {KIND_OPTIONS.map((option) => (
            <Button
              key={option.value}
              type="button"
              variant={kindFilter === option.value ? "default" : "outline"}
              size="sm"
              aria-pressed={kindFilter === option.value}
              onClick={() => setKindFilter(option.value)}
            >
              {option.label}
            </Button>
          ))}
        </div>

        {tracksQuery.isPending && (
          <div className="space-y-3" aria-busy="true" aria-label="Loading tracks">
            {[0, 1, 2, 3].map((i) => (
              <Skeleton key={i} className="h-20 w-full rounded-sm bg-card" />
            ))}
          </div>
        )}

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
              <div className="border-t border-border py-14 text-center text-sm text-muted-foreground">
                No tracks published yet
              </div>
            ) : (
              <div className="divide-y divide-border border-y border-border">
                {tracksQuery.data.items.map((track) => (
                  <div
                    key={track.id}
                    className="flex flex-col gap-4 py-5 sm:flex-row sm:items-center sm:justify-between"
                  >
                    <div className="min-w-0 max-w-2xl space-y-1">
                      <div className="flex flex-wrap items-center gap-2.5">
                        <h2 className="text-base font-medium text-foreground">
                          <Link
                            href={`/tracks/${encodeURIComponent(track.id)}`}
                            className="transition-colors hover:text-primary"
                          >
                            {track.name}
                          </Link>
                        </h2>
                        <span className="font-mono text-[11px] text-muted-foreground">
                          {track.kind === "MAIN" ? "Main" : "Sponsor"}
                        </span>
                        {track.sponsor && (
                          <Link
                            href={`/sponsors/${encodeURIComponent(track.sponsor.id)}`}
                            className="font-mono text-xs text-primary hover:underline"
                          >
                            {track.sponsor.name}
                          </Link>
                        )}
                      </div>
                      {track.description && (
                        <p className="text-xs leading-relaxed text-muted-foreground">
                          {track.description}
                        </p>
                      )}
                    </div>

                    <div className="flex shrink-0 items-center gap-6 text-xs">
                      <span className="font-mono text-muted-foreground tabular-nums">
                        {track.prizes.length}{" "}
                        {track.prizes.length === 1 ? "prize" : "prizes"}
                      </span>
                      <Link
                        href={`/tracks/${encodeURIComponent(track.id)}`}
                        className="inline-flex items-center gap-1 font-medium text-foreground transition-colors hover:text-primary"
                      >
                        <span>View prizes</span>
                        <ArrowRight
                          className="size-3.5"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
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

"use client";

import { useState } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ChevronLeft, Award, Loader2 } from "lucide-react";

import { PublicHeading } from "./public-heading";
import { ExternalLinkChip } from "@/components/projects/external-link-chip";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { useTrack } from "@/hooks/queries/use-tracks";
import { safeExternalUrl } from "@/lib/url";

export function PublicTrackDetailView({ trackId }: { trackId: string }) {
  const trackQuery = useTrack(trackId);
  const eventQuery = useEvent();
  const [failedLogoUrl, setFailedLogoUrl] = useState<string | null>(null);

  if (
    !trackQuery.isFetching &&
    (trackQuery.error?.status === 404 || trackQuery.error?.status === 400)
  ) {
    notFound();
  }

  const track = trackQuery.data;
  const showcaseOpen = Boolean(eventQuery.data?.showcaseOpen);
  const safeSponsorLogo = safeExternalUrl(track?.sponsor?.logoUrl);

  return (
    <div>
      <PublicHeading
        pending={trackQuery.isPending}
        title={track?.name || "Track details"}
        description={
          track
            ? track.kind === "MAIN"
              ? "Main hackathon track"
              : "Sponsor bounty track"
            : "View track prizes and details"
        }
        actions={
          <Link
            href="/tracks"
            className="inline-flex items-center gap-1 py-1 text-sm font-semibold text-muted-foreground transition-colors hover:text-primary"
          >
            <ChevronLeft
              className="size-4"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <span>Back to tracks</span>
          </Link>
        }
      />

      <main className="public-width space-y-14 pt-10 pb-20">
        {trackQuery.isPending && (
          <div
            className="space-y-6"
            aria-busy="true"
            aria-label="Loading track"
          >
            <Skeleton className="h-20 w-full rounded-sm bg-card" />
            <Skeleton className="h-48 w-full rounded-sm bg-card" />
          </div>
        )}

        {!trackQuery.isPending &&
          trackQuery.error &&
          trackQuery.error.status !== 404 &&
          trackQuery.error.status !== 400 && (
            <div
              role="alert"
              className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
            >
              <p className="text-sm text-destructive">
                {trackQuery.error.message}
              </p>
              <Button
                variant="outline"
                disabled={trackQuery.isFetching}
                aria-busy={trackQuery.isFetching}
                onClick={() => void trackQuery.refetch()}
              >
                {trackQuery.isFetching && (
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

        {track && (
          <>
            <section className="flex flex-col gap-6 lg:flex-row lg:items-start lg:justify-between">
              <div className="max-w-2xl space-y-3">
                <p className="whitespace-pre-wrap max-w-[68ch] text-base leading-7 text-foreground/75">
                  {track.description?.trim() ||
                    "No track description provided."}
                </p>
                {showcaseOpen && (
                  <Link
                    href={
                      track.kind === "MAIN"
                        ? `/showcase?mainTrackId=${encodeURIComponent(track.id)}`
                        : `/showcase?sponsorTrackId=${encodeURIComponent(track.id)}`
                    }
                    className="public-action action-glass mt-3"
                  >
                    <span>
                      {track.kind === "MAIN"
                        ? "View projects in this track"
                        : "View winning projects"}
                    </span>
                  </Link>
                )}
              </div>

              {track.sponsor && (
                <div className="flex min-w-0 flex-wrap items-center gap-4 lg:max-w-[35%]  lg:pl-6">
                  {safeSponsorLogo && failedLogoUrl !== safeSponsorLogo && (
                    /* eslint-disable-next-line @next/next/no-img-element */
                    <img
                      src={safeSponsorLogo}
                      alt={track.sponsor.name}
                      referrerPolicy="no-referrer"
                      onError={() => setFailedLogoUrl(safeSponsorLogo)}
                      className="size-10 shrink-0 rounded-xl border border-border object-cover"
                    />
                  )}
                  <div className="space-y-0.5">
                    <p className="text-[11px] text-muted-foreground">
                      Sponsored by
                    </p>
                    <Link
                      href={`/sponsors/${encodeURIComponent(track.sponsor.id)}`}
                      className="text-sm font-medium text-foreground transition-colors hover:text-primary"
                    >
                      {track.sponsor.name}
                    </Link>
                  </div>
                  <ExternalLinkChip
                    href={track.sponsor.websiteUrl}
                    label="Website"
                  />
                </div>
              )}
            </section>

            <section className="public-panel glass-surface space-y-4">
              <h2 className="text-2xl tracking-tight text-foreground">
                Prize tiers
              </h2>
              {track.prizes.length === 0 ? (
                <p className=" text-sm text-muted-foreground">
                  No prizes have been listed for this track yet.
                </p>
              ) : (
                <div className="overflow-x-auto border-t border-border">
                  <table className="w-full text-left text-sm">
                    <thead>
                      <tr className="border-b border-border text-xs text-muted-foreground">
                        <th className="py-3 pr-4 font-medium">Tier</th>
                        <th className="py-3 pr-4 font-medium">Prize</th>
                        <th className="py-3 font-medium">Details</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-border">
                      {track.prizes.map((prize) => (
                        <tr key={prize.id}>
                          <td className="py-3.5 pr-4">
                            <span className="inline-flex items-center gap-2 font-medium text-foreground">
                              <Award
                                className="size-4 text-primary"
                                strokeWidth={1.5}
                                aria-hidden="true"
                              />
                              <span>{prize.prizeName}</span>
                            </span>
                          </td>
                          <td className="py-3.5 pr-4 text-sm text-primary">
                            {prize.prize}
                          </td>
                          <td className="py-3.5 text-sm text-muted-foreground">
                            {prize.description ?? "—"}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>
          </>
        )}
      </main>
    </div>
  );
}

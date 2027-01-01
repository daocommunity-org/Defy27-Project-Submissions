"use client";

import { useState } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ArrowLeft, ArrowRight, Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { ExternalLinkChip } from "@/components/projects/external-link-chip";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { usePublicSponsor } from "@/hooks/queries/use-public-sponsors";
import { safeExternalUrl } from "@/lib/url";

export function PublicSponsorDetailView({ sponsorId }: { sponsorId: string }) {
  const sponsorQuery = usePublicSponsor(sponsorId);
  const eventQuery = useEvent();
  const [failedLogoUrl, setFailedLogoUrl] = useState<string | null>(null);

  if (
    !sponsorQuery.isFetching &&
    (sponsorQuery.error?.status === 404 || sponsorQuery.error?.status === 400)
  ) {
    notFound();
  }

  const sponsor = sponsorQuery.data;
  const safeLogo = safeExternalUrl(sponsor?.logoUrl);
  const showcaseOpen = Boolean(eventQuery.data?.showcaseOpen);

  return (
    <div>
      <PageHeader
        index="03"
        title={sponsor?.name || "Sponsor details"}
        description="Sponsor organization, tracks, and prize tiers"
        actions={
          <Link
            href="/sponsors"
            className="inline-flex h-9 items-center gap-1.5 rounded-sm border border-border bg-card px-3 text-xs font-medium text-foreground transition-colors hover:border-foreground/40"
          >
            <ArrowLeft className="size-4" strokeWidth={1.5} aria-hidden="true" />
            <span>Back to sponsors</span>
          </Link>
        }
      />

      <main className="w-full space-y-10 px-6 py-8 sm:px-8">
        {sponsorQuery.isPending && (
          <div className="space-y-6" aria-busy="true" aria-label="Loading sponsor">
            <Skeleton className="h-20 w-full rounded-sm bg-card" />
            <Skeleton className="h-48 w-full rounded-sm bg-card" />
          </div>
        )}

        {!sponsorQuery.isPending &&
          sponsorQuery.error &&
          sponsorQuery.error.status !== 404 &&
          sponsorQuery.error.status !== 400 && (
            <div
              role="alert"
              className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
            >
              <p className="text-sm text-destructive">
                {sponsorQuery.error.message}
              </p>
              <Button
                variant="outline"
                disabled={sponsorQuery.isFetching}
                aria-busy={sponsorQuery.isFetching}
                onClick={() => void sponsorQuery.refetch()}
              >
                {sponsorQuery.isFetching && (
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

        {sponsor && (
          <>
            <section className="flex flex-col gap-5 border-b border-border pb-8 sm:flex-row sm:items-start sm:justify-between">
              <div className="flex min-w-0 items-start gap-4">
                {safeLogo && failedLogoUrl !== safeLogo && (
                  /* eslint-disable-next-line @next/next/no-img-element */
                  <img
                    src={safeLogo}
                    alt={sponsor.name}
                    referrerPolicy="no-referrer"
                    onError={() => setFailedLogoUrl(safeLogo)}
                    className="size-16 shrink-0 rounded-sm border border-border object-cover"
                  />
                )}
                <div className="max-w-2xl space-y-2">
                  <p className="text-sm leading-relaxed text-muted-foreground">
                    {sponsor.description?.trim() ||
                      "No organization description provided."}
                  </p>
                </div>
              </div>
              <div className="shrink-0">
                <ExternalLinkChip href={sponsor.websiteUrl} label="Website" />
              </div>
            </section>

            <section className="space-y-6">
              <h2 className="text-sm font-medium text-foreground">
                Sponsor tracks &amp; prizes
              </h2>

              {sponsor.tracks.length === 0 ? (
                <p className="border-t border-border pt-6 text-sm text-muted-foreground">
                  No sponsor tracks have been published yet.
                </p>
              ) : (
                <div className="divide-y divide-border border-y border-border">
                  {sponsor.tracks.map((track) => (
                    <div key={track.id} className="space-y-4 py-6">
                      <div className="flex flex-wrap items-start justify-between gap-3">
                        <div className="max-w-2xl space-y-1">
                          <h3 className="text-base font-medium text-foreground">
                            <Link
                              href={`/tracks/${encodeURIComponent(track.id)}`}
                              className="transition-colors hover:text-primary"
                            >
                              {track.name}
                            </Link>
                          </h3>
                          {track.description && (
                            <p className="text-xs leading-relaxed text-muted-foreground">
                              {track.description}
                            </p>
                          )}
                        </div>
                        <div className="flex flex-wrap items-center gap-4 text-xs">
                          <Link
                            href={`/tracks/${encodeURIComponent(track.id)}`}
                            className="inline-flex items-center gap-1 text-muted-foreground transition-colors hover:text-primary"
                          >
                            <span>Track details</span>
                            <ArrowRight
                              className="size-3.5"
                              strokeWidth={1.5}
                              aria-hidden="true"
                            />
                          </Link>
                          {showcaseOpen && (
                            <Link
                              href={`/showcase?sponsorTrackId=${encodeURIComponent(track.id)}`}
                              className="inline-flex items-center gap-1 font-medium text-primary hover:underline"
                            >
                              <span>Winning projects</span>
                              <ArrowRight
                                className="size-3.5"
                                strokeWidth={1.5}
                                aria-hidden="true"
                              />
                            </Link>
                          )}
                        </div>
                      </div>

                      {track.prizes.length > 0 && (
                        <div className="overflow-x-auto border-t border-border">
                          <table className="w-full text-left text-xs">
                            <tbody className="divide-y divide-border">
                              {track.prizes.map((prize) => (
                                <tr key={prize.id}>
                                  <td className="py-2.5 pr-4 font-medium text-foreground">
                                    {prize.prizeName}
                                  </td>
                                  <td className="py-2.5 pr-4 font-mono text-primary">
                                    {prize.prize}
                                  </td>
                                  <td className="py-2.5 text-muted-foreground">
                                    {prize.description ?? "—"}
                                  </td>
                                </tr>
                              ))}
                            </tbody>
                          </table>
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </section>
          </>
        )}
      </main>
    </div>
  );
}

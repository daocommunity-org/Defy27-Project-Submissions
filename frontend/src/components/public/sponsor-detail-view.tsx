"use client";

import { useState } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ChevronLeft, Globe, Loader2 } from "lucide-react";

import { PublicHeading } from "./public-heading";
import { SponsorSocialLinks } from "./sponsor-social-links";
import { Button } from "@/components/ui/button";
import { MarkdownProse } from "@/components/ui/markdown-prose";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { usePublicSponsor } from "@/hooks/queries/use-public-sponsors";
import { stripMarkdown } from "@/lib/markdown";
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
  const safeWebsite = safeExternalUrl(sponsor?.websiteUrl);
  const showcaseOpen = Boolean(eventQuery.data?.showcaseOpen);

  return (
    <div>
      <PublicHeading
        pending={sponsorQuery.isPending}
        title={sponsor?.name || "Sponsor details"}
        actions={
          <Link
            href="/sponsors"
            className="inline-flex items-center gap-1 py-1 text-sm font-semibold text-muted-foreground transition-colors hover:text-primary"
          >
            <ChevronLeft
              className="size-4"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <span>Back to sponsors</span>
          </Link>
        }
      />

      <main className="public-width space-y-14 pt-10 pb-20">
        {sponsorQuery.isPending && (
          <div
            className="space-y-6"
            aria-busy="true"
            aria-label="Loading sponsor"
          >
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
            <section className="space-y-6">
              <div className="flex min-w-0 flex-col gap-5 sm:flex-row sm:items-start">
                {safeLogo && failedLogoUrl !== safeLogo ? (
                  /* eslint-disable-next-line @next/next/no-img-element */
                  <img
                    src={safeLogo}
                    alt={sponsor.name}
                    referrerPolicy="no-referrer"
                    onError={() => setFailedLogoUrl(safeLogo)}
                    className="size-16 shrink-0 rounded-xl object-contain"
                  />
                ) : (
                  <span
                    aria-hidden="true"
                    className="grid size-16 shrink-0 place-items-center rounded-xl bg-secondary text-2xl font-medium text-primary"
                  >
                    {sponsor.name.slice(0, 1)}
                  </span>
                )}
                <div className="min-w-0 flex-1 space-y-6">
                  {sponsor.description?.trim() ? (
                    <MarkdownProse content={sponsor.description} />
                  ) : (
                    <p className="text-sm text-muted-foreground">
                      No organization description provided.
                    </p>
                  )}

                  {(safeWebsite ||
                    sponsor.xUrl ||
                    sponsor.linkedinUrl ||
                    sponsor.instagramUrl ||
                    sponsor.githubUrl ||
                    sponsor.discordUrl ||
                    sponsor.telegramUrl) && (
                    <div className="flex flex-wrap items-center gap-2 border-t border-border pt-5">
                      {safeWebsite && (
                        <a
                          href={safeWebsite}
                          target="_blank"
                          rel="noopener noreferrer"
                          className="inline-flex h-9 items-center gap-2 rounded-full border border-primary/40 bg-primary/10 px-4 text-xs font-medium text-primary transition-colors hover:border-primary/70 hover:bg-primary/15"
                        >
                          <Globe className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
                          <span>Website</span>
                        </a>
                      )}
                      <SponsorSocialLinks urls={sponsor} variant="chips" />
                    </div>
                  )}
                </div>
              </div>
            </section>

            <section className="space-y-6">
              <h2 className="text-2xl tracking-tight text-foreground">
                Sponsor tracks &amp; prizes
              </h2>

              {sponsor.tracks.length === 0 ? (
                <p className=" text-sm text-muted-foreground">
                  No sponsor tracks have been published yet.
                </p>
              ) : (
                <div className="space-y-4">
                  {sponsor.tracks.map((track) => (
                    <div
                      key={track.id}
                      className="public-panel glass-surface space-y-5"
                    >
                      <div className="flex flex-wrap items-start justify-between gap-3">
                        <div className="max-w-2xl space-y-1">
                          <h3 className="text-2xl tracking-tight text-foreground">
                            <Link
                              href={`/tracks/${encodeURIComponent(track.id)}`}
                              className="transition-colors hover:text-primary"
                            >
                              {track.name}
                            </Link>
                          </h3>
                          {track.description && (
                            <p className="line-clamp-3 max-w-[68ch] text-sm leading-6 text-foreground/75">
                              {stripMarkdown(track.description)}
                            </p>
                          )}
                          {(track.qualificationRequirements.length > 0 ||
                            track.extraPoints.length > 0 ||
                            track.resources.length > 0) && (
                            <p className="text-xs text-muted-foreground">
                              {[
                                track.qualificationRequirements.length > 0
                                  ? `${track.qualificationRequirements.length} requirements`
                                  : null,
                                track.extraPoints.length > 0
                                  ? `${track.extraPoints.length} extra points`
                                  : null,
                                track.resources.length > 0
                                  ? `${track.resources.length} resources`
                                  : null,
                              ]
                                .filter(Boolean)
                                .join(" · ")}
                            </p>
                          )}
                        </div>
                        <div className="flex flex-wrap items-center gap-4 text-xs">
                          <Link
                            href={`/tracks/${encodeURIComponent(track.id)}`}
                            className="public-action action-glass compact-action"
                          >
                            <span>Track details</span>
                          </Link>
                          {showcaseOpen && (
                            <Link
                              href={`/showcase?sponsorTrackId=${encodeURIComponent(track.id)}`}
                              className="public-action action-lime compact-action"
                            >
                              <span>Winning projects</span>
                            </Link>
                          )}
                        </div>
                      </div>

                      {track.prizes.length > 0 && (
                        <div className="overflow-x-auto border-t border-border">
                          <table className="w-full text-left text-sm">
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

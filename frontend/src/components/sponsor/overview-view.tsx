"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { notFound, useRouter } from "next/navigation";
import { ArrowRight, Download, ExternalLink, Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useDownloadSponsorProjectsCsv } from "@/hooks/mutations/use-sponsor-export-mutation";
import { useEvent } from "@/hooks/queries/use-event";
import { useMyProfile } from "@/hooks/queries/use-my-profile";
import { useSponsorStats } from "@/hooks/queries/use-sponsor-stats";
import { formatEventDate } from "@/lib/event-format";
import { safeExternalUrl } from "@/lib/url";

export function SponsorOverviewView() {
  const router = useRouter();
  const statsQuery = useSponsorStats();
  const profileQuery = useMyProfile();
  const eventQuery = useEvent();
  const exportMutation = useDownloadSponsorProjectsCsv();
  const [failedLogoUrl, setFailedLogoUrl] = useState<string | null>(null);

  useEffect(() => {
    if (
      statsQuery.error?.status === 401 ||
      profileQuery.error?.status === 401 ||
      exportMutation.error?.status === 401
    ) {
      router.replace("/login");
    }
  }, [
    statsQuery.error?.status,
    profileQuery.error?.status,
    exportMutation.error?.status,
    router,
  ]);

  if (
    statsQuery.error?.status === 403 ||
    profileQuery.error?.status === 403 ||
    exportMutation.error?.status === 403
  ) {
    notFound();
  }

  const stats = statsQuery.data;
  const sponsor = profileQuery.data?.sponsor ?? null;
  const event = eventQuery.data ?? null;
  const safeOrgWebsite = safeExternalUrl(sponsor?.websiteUrl);
  const safeOrgLogo = safeExternalUrl(sponsor?.logoUrl);

  return (
    <div>
      <PageHeader
        index="01"
        title="Sponsor overview"
        description={
          sponsor
            ? `Review submitted projects and track applicants for ${sponsor.name}`
            : "Review submitted projects and applications to your tracks"
        }
        actions={
          <Button
            type="button"
            variant="outline"
            disabled={exportMutation.isPending}
            aria-busy={exportMutation.isPending}
            onClick={() => exportMutation.mutate(undefined)}
          >
            {exportMutation.isPending ? (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            ) : (
              <Download
                className="size-4"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Export CSV</span>
          </Button>
        }
      />

      <main className="w-full space-y-10 px-6 py-8 sm:px-8">
        {exportMutation.error && (
          <p role="alert" className="text-sm text-destructive">
            {exportMutation.error.message}
          </p>
        )}

        {exportMutation.data?.truncated && (
          <p className="text-xs text-warning">
            Export was truncated at the server row limit
          </p>
        )}

        {statsQuery.isPending && (
          <div
            className="space-y-8"
            aria-busy="true"
            aria-label="Loading sponsor overview"
          >
            <div className="grid gap-6 border-b border-border pb-8 sm:grid-cols-3">
              {[0, 1, 2].map((i) => (
                <Skeleton key={i} className="h-20 w-full rounded-sm bg-card" />
              ))}
            </div>
            <Skeleton className="h-56 w-full rounded-sm bg-card" />
          </div>
        )}

        {!statsQuery.isPending && statsQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {statsQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={statsQuery.isFetching}
              aria-busy={statsQuery.isFetching}
              onClick={() => void statsQuery.refetch()}
            >
              {statsQuery.isFetching && (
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

        {stats && (
          <>
            <section
              aria-label="Summary metrics"
              className="grid gap-8 border-b border-border pb-8 sm:grid-cols-3"
            >
              <div className="space-y-1.5">
                <p className="text-xs text-muted-foreground">
                  Submitted projects
                </p>
                <p className="font-mono text-3xl font-medium text-foreground tabular-nums">
                  {stats.totalSubmittedProjects}
                </p>
                <Link
                  href="/sponsor/projects"
                  className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                >
                  <span>Browse all</span>
                  <ArrowRight
                    className="size-3.5"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Link>
              </div>

              <div className="space-y-1.5">
                <p className="text-xs text-muted-foreground">
                  Applied to your tracks
                </p>
                <p className="font-mono text-3xl font-medium text-primary tabular-nums">
                  {stats.appliedToUsCount}
                </p>
                <Link
                  href="/sponsor/projects?appliedToUs=true"
                  className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                >
                  <span>View applicants</span>
                  <ArrowRight
                    className="size-3.5"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Link>
              </div>

              <div className="space-y-1.5">
                <p className="text-xs text-muted-foreground">
                  Your sponsor tracks
                </p>
                <p className="font-mono text-3xl font-medium text-foreground tabular-nums">
                  {stats.tracks.length}
                </p>
                <p className="text-xs text-muted-foreground">
                  Scoped to your organization
                </p>
              </div>
            </section>

            <section className="grid gap-10 lg:grid-cols-12">
              <div className="space-y-4 lg:col-span-8">
                <div className="flex items-baseline justify-between gap-2">
                  <h2 className="text-sm font-medium text-foreground">
                    Your sponsor tracks
                  </h2>
                  <Link
                    href="/sponsor/projects"
                    className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                  >
                    <span>All projects</span>
                    <ArrowRight
                      className="size-3.5"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  </Link>
                </div>

                {stats.tracks.length === 0 ? (
                  <div className="border-t border-border py-10 text-sm text-muted-foreground">
                    No sponsor tracks are linked to your organization yet
                  </div>
                ) : (
                  <div className="overflow-x-auto border-t border-border">
                    <table className="w-full text-left text-sm">
                      <thead>
                        <tr className="border-b border-border text-xs text-muted-foreground">
                          <th className="py-3 pr-4 font-medium">Track</th>
                          <th className="py-3 pr-4 font-medium">Applicants</th>
                          <th className="py-3 pr-4 font-medium">Rated</th>
                          <th className="py-3 pr-4 font-medium">Avg rating</th>
                          <th className="py-3 text-right font-medium">
                            Action
                          </th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-border">
                        {stats.tracks.map((track) => (
                          <tr key={track.trackId}>
                            <td className="py-3.5 pr-4 font-medium text-foreground">
                              {track.trackName}
                            </td>
                            <td className="py-3.5 pr-4 font-mono text-xs text-foreground tabular-nums">
                              {track.submittedApplicantCount}
                            </td>
                            <td className="py-3.5 pr-4 font-mono text-xs text-muted-foreground tabular-nums">
                              {track.ratedCount}
                            </td>
                            <td className="py-3.5 pr-4 font-mono text-xs tabular-nums">
                              {track.averageFeedbackRating !== null ? (
                                <span className="text-primary">
                                  {track.averageFeedbackRating.toFixed(1)} / 10
                                </span>
                              ) : (
                                <span className="text-muted-foreground">—</span>
                              )}
                            </td>
                            <td className="py-3.5 text-right">
                              <Link
                                href={`/sponsor/projects?trackId=${encodeURIComponent(track.trackId)}`}
                                className="inline-flex items-center gap-1 text-xs font-medium text-foreground transition-colors hover:text-primary"
                              >
                                <span>View applicants</span>
                                <ArrowRight
                                  className="size-3.5"
                                  strokeWidth={1.5}
                                  aria-hidden="true"
                                />
                              </Link>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                )}
              </div>

              <div className="space-y-8 border-t border-border pt-8 lg:col-span-4 lg:border-l lg:border-t-0 lg:pl-8 lg:pt-0">
                <div className="space-y-3">
                  <h2 className="text-sm font-medium text-foreground">
                    Organization
                  </h2>
                  {profileQuery.isPending ? (
                    <Skeleton className="h-16 w-full rounded-sm bg-card" />
                  ) : profileQuery.error ? (
                    <p
                      role="alert"
                      className="border-t border-border pt-4 text-xs text-destructive"
                    >
                      {profileQuery.error.message}
                    </p>
                  ) : sponsor ? (
                    <div className="space-y-3 border-t border-border pt-4">
                      <div className="flex items-center gap-3">
                        {safeOrgLogo && failedLogoUrl !== safeOrgLogo && (
                          /* eslint-disable-next-line @next/next/no-img-element */
                          <img
                            src={safeOrgLogo}
                            alt={sponsor.name}
                            referrerPolicy="no-referrer"
                            onError={() => setFailedLogoUrl(safeOrgLogo)}
                            className="size-10 shrink-0 rounded-sm border border-border object-cover"
                          />
                        )}
                        <div className="min-w-0">
                          <p className="truncate text-sm font-medium text-foreground">
                            {sponsor.name}
                          </p>
                          {safeOrgWebsite && (
                            <a
                              href={safeOrgWebsite}
                              target="_blank"
                              rel="noopener noreferrer"
                              className="inline-flex items-center gap-1 text-xs text-primary hover:underline"
                            >
                              <span>Website</span>
                              <ExternalLink
                                className="size-3"
                                strokeWidth={1.5}
                                aria-hidden="true"
                              />
                            </a>
                          )}
                        </div>
                      </div>
                    </div>
                  ) : (
                    <p className="border-t border-border pt-4 text-xs text-muted-foreground">
                      Organization details are managed by event organizers
                    </p>
                  )}
                </div>

                <div className="space-y-3">
                  <h2 className="text-sm font-medium text-foreground">
                    Event schedule
                  </h2>
                  {eventQuery.isPending ? (
                    <Skeleton className="h-24 w-full rounded-sm bg-card" />
                  ) : eventQuery.error ? (
                    <p
                      role="alert"
                      className="border-t border-border pt-4 text-xs text-destructive"
                    >
                      {eventQuery.error.message}
                    </p>
                  ) : event ? (
                    <dl className="divide-y divide-border border-t border-border text-xs">
                      <div className="flex items-center justify-between gap-4 py-2.5">
                        <dt className="text-muted-foreground">Status</dt>
                        <dd className="font-mono text-foreground">
                          {event.phase === "ACTIVE"
                            ? "Open"
                            : event.phase === "UPCOMING"
                              ? "Upcoming"
                              : "Ended"}
                        </dd>
                      </div>
                      <div className="flex items-center justify-between gap-4 py-2.5">
                        <dt className="text-muted-foreground">Opens</dt>
                        <dd className="font-mono text-foreground tabular-nums">
                          {formatEventDate(event.startAt, event.timezone)}
                        </dd>
                      </div>
                      <div className="flex items-center justify-between gap-4 py-2.5">
                        <dt className="text-muted-foreground">Deadline</dt>
                        <dd className="font-mono text-foreground tabular-nums">
                          {formatEventDate(event.endAt, event.timezone)}
                        </dd>
                      </div>
                      <div className="flex items-center justify-between gap-4 py-2.5">
                        <dt className="text-muted-foreground">Showcase</dt>
                        <dd className="font-mono text-foreground tabular-nums">
                          {formatEventDate(
                            event.showcaseReleaseAt,
                            event.timezone,
                          )}
                        </dd>
                      </div>
                    </dl>
                  ) : (
                    <p className="border-t border-border pt-4 text-xs text-muted-foreground">
                      Schedule has not been published yet
                    </p>
                  )}
                </div>
              </div>
            </section>
          </>
        )}
      </main>
    </div>
  );
}

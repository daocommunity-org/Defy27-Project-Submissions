"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { notFound, useRouter } from "next/navigation";
import { Download, ExternalLink, Loader2 } from "lucide-react";

import { OverviewLoading } from "@/components/layout/overview-loading";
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
    <main>
      {statsQuery.isPending && <OverviewLoading />}
      {!statsQuery.isPending && (
        <header className="vista">
          <div className="vista-status">Sponsor workspace</div>
          <h1
            className={
              sponsor && sponsor.name.length > 22 ? "long-title" : undefined
            }
          >
            {sponsor?.name || "Project review"}
          </h1>
          {stats && (
            <p>
              <strong className="font-medium text-foreground tabular-nums">
                {stats.appliedToUsCount} of {stats.totalSubmittedProjects}{" "}
                submitted projects
              </strong>{" "}
              applied to your tracks
            </p>
          )}
          <div className="vista-actions">
            <Link
              href="/sponsor/projects?appliedToUs=true"
              className="public-action action-lime"
            >
              Review applicants
            </Link>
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
          </div>
        </header>
      )}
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

      {!statsQuery.isPending && statsQuery.error && (
        <div
          role="alert"
          className="glass-surface flex flex-col gap-3 rounded-2xl border-destructive/40 p-5 sm:flex-row sm:items-center sm:justify-between"
        >
          <p className="text-sm text-destructive">{statsQuery.error.message}</p>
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
          <section className="overview-columns">
            <div className="min-w-0">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <h2 className="text-lg font-medium text-foreground">
                  Your tracks
                </h2>
                <Link
                  href="/sponsor/projects"
                  className="text-sm font-medium text-muted-foreground transition-colors hover:text-foreground"
                >
                  All projects
                </Link>
              </div>
              {stats.tracks.length === 0 ? (
                <div className="glass-surface mt-4 rounded-2xl p-6 text-sm font-normal text-muted-foreground">
                  Your organization has no tracks yet
                </div>
              ) : (
                <ul className="mt-4 space-y-3">
                  {stats.tracks.map((track) => (
                    <li key={track.trackId}>
                      <Link
                        href={`/sponsor/projects?trackId=${encodeURIComponent(track.trackId)}`}
                        className="glass-surface group block rounded-2xl p-5 transition-colors hover:border-foreground/25 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                        aria-label={`View applicants for ${track.trackName}`}
                      >
                        <div className="flex flex-wrap items-center justify-between gap-2">
                          <h3 className="text-base font-medium text-foreground transition-colors group-hover:text-primary">
                            {track.trackName}
                          </h3>
                          <span className="font-mono text-xs font-normal text-muted-foreground tabular-nums">
                            {track.submittedApplicantCount}{" "}
                            {track.submittedApplicantCount === 1
                              ? "applicant"
                              : "applicants"}
                          </span>
                        </div>
                        <div className="my-3.5 h-1.5 overflow-hidden rounded-full bg-foreground/10">
                          <div
                            className="h-full rounded-full bg-primary"
                            style={{
                              width: `${track.averageFeedbackRating !== null ? (track.averageFeedbackRating / 10) * 100 : 0}%`,
                            }}
                          />
                        </div>
                        <div className="flex flex-wrap items-center justify-between gap-2 text-xs font-normal text-muted-foreground tabular-nums">
                          <span>Developer experience feedback</span>
                          <span className="font-mono text-foreground">
                            {track.averageFeedbackRating === null
                              ? "No feedback yet"
                              : `${track.averageFeedbackRating.toFixed(1)} / 10`}
                          </span>
                        </div>
                      </Link>
                    </li>
                  ))}
                </ul>
              )}
            </div>
            <div className="space-y-9">
              <div className="space-y-3">
                <h2 className="text-sm font-medium text-foreground">
                  Organization
                </h2>
                {profileQuery.isPending ? (
                  <Skeleton className="h-16 w-full rounded-xl" />
                ) : profileQuery.error ? (
                  <p role="alert" className="text-xs text-destructive">
                    {profileQuery.error.message}
                  </p>
                ) : sponsor ? (
                  <div className="flex items-center gap-3">
                    {safeOrgLogo && failedLogoUrl !== safeOrgLogo && (
                      /* eslint-disable-next-line @next/next/no-img-element */
                      <img
                        src={safeOrgLogo}
                        alt={sponsor.name}
                        referrerPolicy="no-referrer"
                        onError={() => setFailedLogoUrl(safeOrgLogo)}
                        className="size-10 shrink-0 rounded-xl object-cover"
                      />
                    )}
                    <div className="min-w-0">
                      <p className="truncate text-sm font-normal text-foreground">
                        {sponsor.name}
                      </p>
                      {safeOrgWebsite && (
                        <a
                          href={safeOrgWebsite}
                          target="_blank"
                          rel="noopener noreferrer"
                          className="inline-flex items-center gap-1 text-xs font-normal text-muted-foreground transition-colors hover:text-primary"
                        >
                          <span>Website</span>
                          <ExternalLink
                            className="size-3.5"
                            strokeWidth={1.5}
                            aria-hidden="true"
                          />
                        </a>
                      )}
                    </div>
                  </div>
                ) : (
                  <p className="text-xs font-normal text-muted-foreground">
                    Organization details are managed by event organizers
                  </p>
                )}
              </div>

              <div className="space-y-3">
                <h2 className="text-sm font-medium text-foreground">
                  Event schedule
                </h2>
                {eventQuery.isPending ? (
                  <Skeleton className="h-24 w-full rounded-xl" />
                ) : eventQuery.error ? (
                  <p role="alert" className="text-xs text-destructive">
                    {eventQuery.error.message}
                  </p>
                ) : event ? (
                  <dl className="space-y-2.5 text-sm font-normal">
                    <div className="flex items-center justify-between gap-4">
                      <dt className="text-muted-foreground">Status</dt>
                      <dd className="text-foreground">
                        {event.phase === "ACTIVE"
                          ? "Open"
                          : event.phase === "UPCOMING"
                            ? "Upcoming"
                            : "Ended"}
                      </dd>
                    </div>
                    <div className="flex items-center justify-between gap-4">
                      <dt className="text-muted-foreground">Opens</dt>
                      <dd className="text-foreground tabular-nums">
                        {formatEventDate(event.startAt, event.timezone)}
                      </dd>
                    </div>
                    <div className="flex items-center justify-between gap-4">
                      <dt className="text-muted-foreground">Deadline</dt>
                      <dd className="text-foreground tabular-nums">
                        {formatEventDate(event.endAt, event.timezone)}
                      </dd>
                    </div>
                    <div className="flex items-center justify-between gap-4">
                      <dt className="text-muted-foreground">Showcase</dt>
                      <dd className="text-foreground tabular-nums">
                        {formatEventDate(
                          event.showcaseReleaseAt,
                          event.timezone,
                        )}
                      </dd>
                    </div>
                  </dl>
                ) : (
                  <p className="text-xs font-normal text-muted-foreground">
                    Schedule has not been published yet
                  </p>
                )}
              </div>
            </div>
          </section>
        </>
      )}
    </main>
  );
}

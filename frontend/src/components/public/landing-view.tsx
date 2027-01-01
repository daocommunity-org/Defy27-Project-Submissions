"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { ArrowRight, ExternalLink, Loader2 } from "lucide-react";

import { Button, buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { useMe } from "@/hooks/queries/use-me";
import { usePublicSponsors } from "@/hooks/queries/use-public-sponsors";
import { useTracks } from "@/hooks/queries/use-tracks";
import { useServerClock } from "@/hooks/use-server-clock";
import { formatCountdown, formatEventDate } from "@/lib/event-format";
import { safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";
import { roleDashboardPath } from "@/types/api/common";

export function PublicLandingView() {
  const eventQuery = useEvent();
  const meQuery = useMe();
  const tracksQuery = useTracks();
  const sponsorsQuery = usePublicSponsors({ page: 1, limit: 8 });
  const nowMs = useServerClock(eventQuery.data?.serverNow);
  const [failedLogos, setFailedLogos] = useState<Set<string>>(() => new Set());

  const event = eventQuery.data ?? null;
  const me = meQuery.data ?? null;

  let countdownLabel: string | null = null;
  let countdownTargetIso: string | null = null;
  if (event) {
    if (event.phase === "UPCOMING") {
      countdownLabel = "Submissions open in";
      countdownTargetIso = event.startAt;
    } else if (event.phase === "ACTIVE") {
      countdownLabel = "Submission deadline in";
      countdownTargetIso = event.endAt;
    } else if (!event.showcaseOpen) {
      countdownLabel = "Showcase releases in";
      countdownTargetIso = event.showcaseReleaseAt;
    }
  }

  const refetchedTargetRef = useRef<string | null>(null);
  const remainingMs =
    countdownTargetIso && nowMs !== null
      ? Math.max(0, Date.parse(countdownTargetIso) - nowMs)
      : null;

  useEffect(() => {
    if (
      countdownTargetIso &&
      remainingMs === 0 &&
      refetchedTargetRef.current !== countdownTargetIso
    ) {
      refetchedTargetRef.current = countdownTargetIso;
      void eventQuery.refetch();
    }
  }, [countdownTargetIso, remainingMs, eventQuery]);

  const phaseText = event
    ? event.phase === "ACTIVE"
      ? "Submissions open"
      : event.phase === "UPCOMING"
        ? "Upcoming"
        : event.showcaseOpen
          ? "Showcase live"
          : "Judging in progress"
    : null;

  const markLogoFailed = (url: string) => {
    setFailedLogos((prev) => {
      if (prev.has(url)) return prev;
      const next = new Set(prev);
      next.add(url);
      return next;
    });
  };

  const trackPreviews = (tracksQuery.data?.items ?? []).slice(0, 6);
  const sponsorPreviews = sponsorsQuery.data?.items ?? [];

  return (
    <main className="w-full">
      <section className="border-b border-border px-6 py-14 sm:px-8 sm:py-20">
        <div className="flex flex-col gap-10 lg:flex-row lg:items-end lg:justify-between">
          <div className="max-w-2xl space-y-5">
            {eventQuery.isPending ? (
              <Skeleton className="h-5 w-36 rounded-sm bg-card" />
            ) : (
              phaseText && (
                <div className="inline-flex items-center gap-2 font-mono text-xs text-primary">
                  <span className="size-1.5 bg-primary" aria-hidden="true" />
                  <span>{phaseText}</span>
                </div>
              )
            )}

            <h1 className="text-4xl font-medium tracking-tight text-foreground sm:text-5xl">
              {event?.name || "Defy '27"}
            </h1>

            <p className="max-w-xl text-base leading-relaxed text-muted-foreground">
              Explore hackathon tracks, sponsor prizes, and submitted Web3
              builds. Teams form, build, and submit projects before the hard
              deadline; winning builds are featured in the public showcase.
            </p>

            <div className="flex flex-wrap items-center gap-3 pt-2">
              {event?.showcaseOpen ? (
                <Link
                  href="/showcase"
                  className={cn(buttonVariants({ size: "lg" }))}
                >
                  <span>Explore showcase</span>
                  <ArrowRight
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Link>
              ) : meQuery.isPending ? (
                <Skeleton className="h-10 w-44 rounded-sm bg-card" />
              ) : me ? (
                <Link
                  href={roleDashboardPath(me.role)}
                  className={cn(buttonVariants({ size: "lg" }))}
                >
                  <span>Open portal</span>
                  <ArrowRight
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Link>
              ) : (
                <Link
                  href="/login"
                  className={cn(buttonVariants({ size: "lg" }))}
                >
                  <span>Sign in to participate</span>
                  <ArrowRight
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Link>
              )}

              <Link
                href="/tracks"
                className={cn(buttonVariants({ variant: "outline", size: "lg" }))}
              >
                <span>View tracks</span>
              </Link>
            </div>
          </div>

          {countdownLabel && (
            <div className="space-y-1.5 border-l border-border pl-6">
              <p className="text-xs text-muted-foreground">{countdownLabel}</p>
              <p className="font-mono text-2xl font-medium text-foreground tabular-nums sm:text-3xl">
                {remainingMs !== null ? formatCountdown(remainingMs) : "—"}
              </p>
              {countdownTargetIso && event && (
                <p className="font-mono text-xs text-muted-foreground tabular-nums">
                  {formatEventDate(countdownTargetIso, event.timezone)}
                </p>
              )}
            </div>
          )}
        </div>
      </section>

      <section
        aria-label="Event schedule"
        className="border-b border-border px-6 py-8 sm:px-8"
      >
        {eventQuery.isPending ? (
          <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
            {[0, 1, 2, 3].map((i) => (
              <Skeleton key={i} className="h-14 w-full rounded-sm bg-card" />
            ))}
          </div>
        ) : eventQuery.error ? (
          <div
            role="alert"
            className="flex flex-wrap items-center justify-between gap-3"
          >
            <p className="text-sm text-destructive">
              {eventQuery.error.message}
            </p>
            <Button
              variant="outline"
              size="sm"
              disabled={eventQuery.isFetching}
              aria-busy={eventQuery.isFetching}
              onClick={() => void eventQuery.refetch()}
            >
              {eventQuery.isFetching && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Retry</span>
            </Button>
          </div>
        ) : event ? (
          <dl className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
            <div className="space-y-1">
              <dt className="text-xs text-muted-foreground">
                Submissions open
              </dt>
              <dd className="font-mono text-sm text-foreground tabular-nums">
                {formatEventDate(event.startAt, event.timezone)}
              </dd>
            </div>
            <div className="space-y-1">
              <dt className="text-xs text-muted-foreground">Hard deadline</dt>
              <dd className="font-mono text-sm text-foreground tabular-nums">
                {formatEventDate(event.endAt, event.timezone)}
              </dd>
            </div>
            <div className="space-y-1">
              <dt className="text-xs text-muted-foreground">
                Showcase release
              </dt>
              <dd className="font-mono text-sm text-foreground tabular-nums">
                {formatEventDate(event.showcaseReleaseAt, event.timezone)}
              </dd>
            </div>
            <div className="space-y-1">
              <dt className="text-xs text-muted-foreground">Team size</dt>
              <dd className="font-mono text-sm text-foreground tabular-nums">
                {event.minTeamSize}–{event.maxTeamSize} members
              </dd>
            </div>
          </dl>
        ) : (
          <p className="text-sm text-muted-foreground">
            Event schedule has not been published yet.
          </p>
        )}
      </section>

      <section className="grid gap-12 px-6 py-12 sm:px-8 lg:grid-cols-12">
        <div className="space-y-5 lg:col-span-7">
          <div className="flex items-baseline justify-between gap-4 border-b border-border pb-3">
            <h2 className="text-lg font-medium text-foreground">
              Tracks &amp; prizes
            </h2>
            <Link
              href="/tracks"
              className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
            >
              <span>View all tracks</span>
              <ArrowRight
                className="size-3.5"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            </Link>
          </div>

          {tracksQuery.isPending ? (
            <div className="space-y-3" aria-busy="true" aria-label="Loading tracks">
              {[0, 1, 2].map((i) => (
                <Skeleton key={i} className="h-14 w-full rounded-sm bg-card" />
              ))}
            </div>
          ) : tracksQuery.error ? (
            <p role="alert" className="text-sm text-destructive">
              {tracksQuery.error.message}
            </p>
          ) : trackPreviews.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              Tracks will be published soon.
            </p>
          ) : (
            <div className="divide-y divide-border">
              {trackPreviews.map((track) => (
                <Link
                  key={track.id}
                  href={`/tracks/${encodeURIComponent(track.id)}`}
                  className="group flex items-center justify-between gap-4 py-4 transition-colors hover:bg-card/40"
                >
                  <div className="min-w-0 space-y-0.5">
                    <div className="flex flex-wrap items-center gap-2.5">
                      <span className="font-medium text-foreground transition-colors group-hover:text-primary">
                        {track.name}
                      </span>
                      <span className="font-mono text-[11px] text-muted-foreground">
                        {track.kind === "MAIN" ? "Main" : "Sponsor"}
                      </span>
                    </div>
                    {track.description && (
                      <p className="max-w-lg truncate text-xs text-muted-foreground">
                        {track.description}
                      </p>
                    )}
                  </div>
                  <div className="flex shrink-0 items-center gap-2 font-mono text-xs text-muted-foreground tabular-nums">
                    <span>
                      {track.prizes.length}{" "}
                      {track.prizes.length === 1 ? "prize" : "prizes"}
                    </span>
                    <ArrowRight
                      className="size-3.5 transition-colors group-hover:text-primary"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  </div>
                </Link>
              ))}
            </div>
          )}
        </div>

        <div className="space-y-5 lg:col-span-5 lg:border-l lg:border-border lg:pl-10">
          <div className="flex items-baseline justify-between gap-4 border-b border-border pb-3">
            <h2 className="text-lg font-medium text-foreground">Sponsors</h2>
            <Link
              href="/sponsors"
              className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
            >
              <span>All sponsors</span>
              <ArrowRight
                className="size-3.5"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            </Link>
          </div>

          {sponsorsQuery.isPending ? (
            <div className="space-y-3" aria-busy="true" aria-label="Loading sponsors">
              {[0, 1, 2].map((i) => (
                <Skeleton key={i} className="h-12 w-full rounded-sm bg-card" />
              ))}
            </div>
          ) : sponsorsQuery.error ? (
            <p role="alert" className="text-sm text-destructive">
              {sponsorsQuery.error.message}
            </p>
          ) : sponsorPreviews.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              Sponsor organizations will be listed here soon.
            </p>
          ) : (
            <div className="divide-y divide-border">
              {sponsorPreviews.map((sponsor) => {
                const safeLogo = safeExternalUrl(sponsor.logoUrl);
                const safeWebsite = safeExternalUrl(sponsor.websiteUrl);
                return (
                  <div
                    key={sponsor.id}
                    className="flex items-center justify-between gap-3 py-3.5"
                  >
                    <Link
                      href={`/sponsors/${encodeURIComponent(sponsor.id)}`}
                      className="flex min-w-0 items-center gap-3 text-sm font-medium text-foreground transition-colors hover:text-primary"
                    >
                      {safeLogo && !failedLogos.has(safeLogo) && (
                        /* eslint-disable-next-line @next/next/no-img-element */
                        <img
                          src={safeLogo}
                          alt={sponsor.name}
                          referrerPolicy="no-referrer"
                          onError={() => markLogoFailed(safeLogo)}
                          className="size-8 shrink-0 rounded-sm border border-border object-cover"
                        />
                      )}
                      <span className="truncate">{sponsor.name}</span>
                    </Link>
                    {safeWebsite && (
                      <a
                        href={safeWebsite}
                        target="_blank"
                        rel="noopener noreferrer"
                        aria-label={`${sponsor.name} website`}
                        className="shrink-0 text-muted-foreground transition-colors hover:text-primary"
                      >
                        <ExternalLink
                          className="size-3.5"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                      </a>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </section>
    </main>
  );
}

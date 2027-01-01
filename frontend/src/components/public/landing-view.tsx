"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import {
  CalendarDays,
  Flag,
  GalleryHorizontalEnd,
  UsersRound,
  Loader2,
  Globe,
} from "lucide-react";

import styles from "./landing.module.css";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { useMe } from "@/hooks/queries/use-me";
import { usePublicSponsors } from "@/hooks/queries/use-public-sponsors";
import { useTracks } from "@/hooks/queries/use-tracks";
import { useServerClock } from "@/hooks/use-server-clock";
import { formatCountdown, formatEventDate } from "@/lib/event-format";
import { safeExternalUrl } from "@/lib/url";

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
          ? null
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

  const eventName = event?.name || "Defy ’27";
  const primaryHref = event?.showcaseOpen
    ? "/showcase"
    : me
      ? roleDashboardPath(me.role)
      : "/login";
  const primaryLabel = event?.showcaseOpen
    ? "Explore showcase"
    : me
      ? "Open portal"
      : "Sign in to submit";

  return (
    <main>
      <section className={styles.hero}>
        <div className={`public-width ${styles.content}`}>
          {eventQuery.isPending ? (
            <Skeleton className="h-5 w-36" />
          ) : (
            phaseText && <p className={styles.status}>{phaseText}</p>
          )}
          {eventQuery.isPending ? (
            <Skeleton className="h-28 w-full max-w-sm" />
          ) : (
            <h1 className={styles.title} data-long={eventName.length > 12}>
              {eventName}
            </h1>
          )}
          <p className={styles.copy}>
            {event?.showcaseOpen
              ? "Explore the projects and meet the teams behind this year’s hackathon."
              : "Choose your track, bring your team together, and submit your hackathon project."}
          </p>
          <div className={styles.actions}>
            {eventQuery.isPending ||
            (!event?.showcaseOpen && meQuery.isPending) ? (
              <Skeleton className="h-13 w-44 rounded-full" />
            ) : (
              <Link href={primaryHref} className="public-action action-lime">
                {primaryLabel}
              </Link>
            )}
            <Link href="/tracks" className="public-action action-glass">
              Browse tracks
            </Link>
          </div>
          {countdownLabel && (
            <div className={styles.clock}>
              <span>{countdownLabel}</span>
              {remainingMs !== null ? (
                <strong>{formatCountdown(remainingMs)}</strong>
              ) : (
                <Skeleton className="h-7 w-40" />
              )}
            </div>
          )}
        </div>
      </section>

      <section
        aria-label="Event schedule"
        className={`public-width glass-surface ${styles.schedule}`}
      >
        {eventQuery.isPending ? (
          <div className="grid grid-cols-2 gap-6 lg:grid-cols-4">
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
          <dl className={styles.facts}>
            <div>
              <dt>
                <CalendarDays aria-hidden="true" />
                Submissions open
              </dt>
              <dd>{formatEventDate(event.startAt, event.timezone)}</dd>
            </div>
            <div>
              <dt>
                <Flag aria-hidden="true" />
                Submission deadline
              </dt>
              <dd>{formatEventDate(event.endAt, event.timezone)}</dd>
            </div>
            <div>
              <dt>
                <GalleryHorizontalEnd aria-hidden="true" />
                Showcase opens
              </dt>
              <dd>
                {formatEventDate(event.showcaseReleaseAt, event.timezone)}
              </dd>
            </div>
            <div>
              <dt>
                <UsersRound aria-hidden="true" />
                Team size
              </dt>
              <dd>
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

      <section className="public-width grid grid-cols-1 gap-14 py-16 lg:py-24 lg:grid-cols-12">
        <div className="min-w-0 space-y-5 lg:col-span-7">
          <div className="flex items-baseline justify-between gap-4 pb-2">
            <h2 className="text-2xl text-foreground sm:text-4xl">
              Tracks &amp; prizes
            </h2>
            <Link
              href="/tracks"
              className="public-action action-glass compact-action"
            >
              <span>All tracks</span>
            </Link>
          </div>

          {tracksQuery.isPending ? (
            <div
              className="space-y-3"
              aria-busy="true"
              aria-label="Loading tracks"
            >
              {[0, 1, 2].map((i) => (
                <Skeleton key={i} className="h-14 w-full rounded-sm bg-card" />
              ))}
            </div>
          ) : tracksQuery.error ? (
            <div
              role="alert"
              className="flex flex-wrap items-center justify-between gap-3 text-sm text-destructive"
            >
              {tracksQuery.error.message}
              <Button
                variant="outline"
                disabled={tracksQuery.isFetching}
                aria-busy={tracksQuery.isFetching}
                onClick={() => void tracksQuery.refetch()}
              >
                {tracksQuery.isFetching && (
                  <Loader2 className="size-4 animate-spin" aria-hidden="true" />
                )}
                Retry
              </Button>
            </div>
          ) : trackPreviews.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              Tracks will be published soon.
            </p>
          ) : (
            <div className="space-y-1">
              {trackPreviews.map((track) => (
                <Link
                  key={track.id}
                  href={`/tracks/${encodeURIComponent(track.id)}`}
                  className="group -mx-3 flex items-center justify-between gap-4 rounded-2xl px-3 py-4 transition-colors hover:bg-foreground/5"
                >
                  <div className="min-w-0 space-y-2">
                    <div className="flex flex-wrap items-center gap-2.5">
                      <span className="text-lg font-semibold text-foreground transition-colors group-hover:text-primary">
                        {track.name}
                      </span>
                      <span className="rounded-full bg-foreground/5 px-2.5 py-1 text-xs text-muted-foreground">
                        {track.kind === "MAIN" ? "Main" : "Sponsor"}
                      </span>
                    </div>
                    {track.description && (
                      <p className="max-w-lg line-clamp-2 text-sm text-muted-foreground">
                        {track.description}
                      </p>
                    )}
                  </div>
                  <div className="flex shrink-0 items-center gap-2 text-sm text-muted-foreground tabular-nums">
                    <span>
                      {track.prizes.length}{" "}
                      {track.prizes.length === 1 ? "prize" : "prizes"}
                    </span>
                  </div>
                </Link>
              ))}
            </div>
          )}
        </div>

        <div className="min-w-0 space-y-5 lg:col-span-5 lg:pl-8">
          <div className="flex items-baseline justify-between gap-4 pb-2">
            <h2 className="text-2xl text-foreground sm:text-4xl">Sponsors</h2>
            <Link
              href="/sponsors"
              className="public-action action-glass compact-action"
            >
              <span>All sponsors</span>
            </Link>
          </div>

          {sponsorsQuery.isPending ? (
            <div
              className="space-y-3"
              aria-busy="true"
              aria-label="Loading sponsors"
            >
              {[0, 1, 2].map((i) => (
                <Skeleton key={i} className="h-12 w-full rounded-sm bg-card" />
              ))}
            </div>
          ) : sponsorsQuery.error ? (
            <div
              role="alert"
              className="flex flex-wrap items-center justify-between gap-3 text-sm text-destructive"
            >
              {sponsorsQuery.error.message}
              <Button
                variant="outline"
                disabled={sponsorsQuery.isFetching}
                aria-busy={sponsorsQuery.isFetching}
                onClick={() => void sponsorsQuery.refetch()}
              >
                {sponsorsQuery.isFetching && (
                  <Loader2 className="size-4 animate-spin" aria-hidden="true" />
                )}
                Retry
              </Button>
            </div>
          ) : sponsorPreviews.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              Sponsor organizations will be listed here soon.
            </p>
          ) : (
            <div className="space-y-1">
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
                      className="flex min-w-0 items-center gap-3 text-lg font-semibold text-foreground transition-colors hover:text-primary"
                    >
                      {safeLogo && !failedLogos.has(safeLogo) ? (
                        /* eslint-disable-next-line @next/next/no-img-element */
                        <img
                          src={safeLogo}
                          alt={sponsor.name}
                          referrerPolicy="no-referrer"
                          onError={() => markLogoFailed(safeLogo)}
                          className="size-11 shrink-0 rounded-2xl bg-foreground object-contain p-1.5"
                        />
                      ) : (
                        <span
                          aria-hidden="true"
                          className="grid size-11 shrink-0 place-items-center rounded-2xl bg-foreground/10 text-lg font-semibold text-primary"
                        >
                          {sponsor.name.slice(0, 1)}
                        </span>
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
                        <Globe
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

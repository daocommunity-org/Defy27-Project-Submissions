"use client";

import Link from "next/link";
import { Download, Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import {
  useExportAdminProjectsCsv,
  useExportAdminTeamsCsv,
} from "@/hooks/mutations/use-admin-export-mutations";
import { useAdminStats } from "@/hooks/queries/use-admin-stats";
import { useEvent } from "@/hooks/queries/use-event";
import { formatEventDate } from "@/lib/event-format";

export function AdminOverviewView({
  mode = "ADMIN",
}: {
  mode?: "ADMIN" | "OC";
}) {
  const isAdmin = mode === "ADMIN";
  const accessHref = isAdmin ? "/admin/access" : "/oc/access";
  const statsQuery = useAdminStats();
  const eventQuery = useEvent();
  const exportTeams = useExportAdminTeamsCsv();
  const exportProjects = useExportAdminProjectsCsv();

  const stats = statsQuery.data;
  const event = eventQuery.data;
  const root = isAdmin ? "/admin" : "/oc";
  const largestTrack =
    stats?.projects.byTrack.reduce(
      (max, track) => Math.max(max, track.submittedCount),
      1,
    ) ?? 1;
  const exportError = exportTeams.error ?? exportProjects.error;

  return (
    <div>
      <PageHeader
        index="01"
        title={event?.name || "Event overview"}
        description={
          event
            ? event.phase === "ACTIVE"
              ? "Submissions open"
              : event.phase === "UPCOMING"
                ? "Submissions open " +
                  formatEventDate(event.startAt, event.timezone)
                : "Submissions closed"
            : "Team and project activity"
        }
        actions={
          <>
            <Button
              type="button"
              variant="outline"
              disabled={exportTeams.isPending}
              aria-busy={exportTeams.isPending}
              onClick={() => exportTeams.mutate()}
            >
              {exportTeams.isPending ? (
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
              <span>Teams CSV</span>
            </Button>
            <Button
              type="button"
              variant="outline"
              disabled={exportProjects.isPending}
              aria-busy={exportProjects.isPending}
              onClick={() => exportProjects.mutate()}
            >
              {exportProjects.isPending ? (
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
              <span>Projects CSV</span>
            </Button>
          </>
        }
      />

      <main className="w-full px-6 sm:px-8">
        {exportError && (
          <div
            role="alert"
            className="border-b border-destructive/60 py-3 text-sm text-destructive"
          >
            {exportError.message}
          </div>
        )}

        {(exportTeams.data?.truncated || exportProjects.data?.truncated) && (
          <div className="border-b border-warning/60 py-3 text-xs text-warning">
            Export was truncated at the server row limit
          </div>
        )}

        {statsQuery.isPending && (
          <div
            className="space-y-8 py-8"
            aria-busy="true"
            aria-label="Loading metrics"
          >
            <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
              {[0, 1, 2, 3].map((i) => (
                <Skeleton key={i} className="h-20 w-3/4 rounded-lg" />
              ))}
            </div>
            <div className="staff-insights">
              {[0, 1].map((i) => (
                <div key={i} className="space-y-6">
                  <Skeleton className="h-6 w-44" />
                  {[0, 1, 2, 3].map((row) => (
                    <Skeleton key={row} className="h-5 w-full" />
                  ))}
                </div>
              ))}
            </div>
          </div>
        )}

        {!statsQuery.isPending && statsQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 py-6 sm:flex-row sm:items-center sm:justify-between"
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
            <section className="staff-summary" aria-label="Event activity">
              <div>
                <Link href={root + "/projects"} className="staff-stat">
                  <strong>{stats.projects.submitted}</strong>
                  <span>Submitted projects</span>
                </Link>
                <p>
                  {stats.projects.draft} drafts, {stats.projects.disqualified}{" "}
                  disqualified
                </p>
              </div>
              <div>
                <Link className="staff-stat" href={root + "/teams"}>
                  <strong>{stats.teams.totalTeams}</strong>
                  <span>Teams</span>
                </Link>
                <p>{stats.teams.validSizeTeams} meet the size requirement</p>
                <p>{stats.teams.totalMembers} members</p>
              </div>
              <div>
                <Link className="staff-stat" href={accessHref}>
                  <strong>{stats.allowlist.totalActive}</strong>
                  <span>Active invitations</span>
                </Link>
                <p>
                  {stats.allowlist.totalRegistered} signed in,{" "}
                  {stats.allowlist.totalRevoked} revoked
                </p>
              </div>
              <div>
                <Link className="staff-stat" href={root + "/projects"}>
                  <strong>{stats.projects.totalAwards}</strong>
                  <span>Awards assigned</span>
                </Link>
                <p>
                  {stats.projects.byTrack.length}{" "}
                  {stats.projects.byTrack.length === 1 ? "track" : "tracks"}
                </p>
              </div>
            </section>
            <section className="staff-insights">
              <div className="min-w-0">
                <div className="flex items-center justify-between pb-4">
                  <h2 className="text-sm font-medium text-foreground">
                    Submissions by track
                  </h2>
                  {isAdmin && (
                    <Link
                      href="/admin/tracks"
                      className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                    >
                      <span>Manage tracks</span>
                    </Link>
                  )}
                </div>

                {stats.projects.byTrack.length === 0 ? (
                  <p className="border-t border-border py-6 text-sm text-muted-foreground">
                    No tracks configured yet
                  </p>
                ) : (
                  <ul className="space-y-6 pt-3">
                    {stats.projects.byTrack.map((track) => (
                      <li key={track.trackId}>
                        <div className="flex items-baseline justify-between gap-5">
                          <div className="flex flex-wrap items-baseline gap-x-3">
                            <span className="font-medium">
                              {track.trackName}
                            </span>
                            <span className="text-xs text-muted-foreground">
                              {track.trackKind === "MAIN" ? "Main" : "Sponsor"}
                            </span>
                          </div>
                          <span className="tabular-nums">
                            {track.submittedCount}
                          </span>
                        </div>
                        <div
                          aria-hidden="true"
                          className="mt-2 h-1.5 overflow-hidden rounded-full bg-border"
                        >
                          <div
                            className="h-full rounded-full bg-primary"
                            style={{
                              width: `${(track.submittedCount / largestTrack) * 100}%`,
                            }}
                          />
                        </div>
                      </li>
                    ))}
                  </ul>
                )}
              </div>

              <div className="staff-facts space-y-10">
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <h2 className="text-sm font-medium text-foreground">
                      Account access
                    </h2>
                    <Link
                      href={accessHref}
                      className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                    >
                      <span>Manage access</span>
                    </Link>
                  </div>
                  <dl className="space-y-3 pt-2">
                    <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                      <dt className="text-muted-foreground">Participants</dt>
                      <dd className="text-sm text-foreground tabular-nums">
                        {stats.allowlist.participant.active} active,{" "}
                        {stats.allowlist.participant.registered} signed in
                      </dd>
                    </div>
                    <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                      <dt className="text-muted-foreground">Sponsors</dt>
                      <dd className="text-sm text-foreground tabular-nums">
                        {stats.allowlist.sponsor.active} active,{" "}
                        {stats.allowlist.sponsor.registered} signed in
                      </dd>
                    </div>
                    {stats.allowlist.oc && (
                      <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                        <dt className="text-muted-foreground">Organizers</dt>
                        <dd className="text-sm text-foreground tabular-nums">
                          {stats.allowlist.oc.active} active,{" "}
                          {stats.allowlist.oc.registered} signed in
                        </dd>
                      </div>
                    )}
                  </dl>
                </div>

                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <h2 className="text-sm font-medium text-foreground">
                      Event schedule
                    </h2>
                    {isAdmin && (
                      <Link
                        href="/admin/event"
                        className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                      >
                        <span>Edit settings</span>
                      </Link>
                    )}
                  </div>
                  {eventQuery.isPending ? (
                    <div className="space-y-2 border-t border-border pt-3">
                      <Skeleton className="h-8 w-full rounded-sm bg-card" />
                      <Skeleton className="h-8 w-full rounded-sm bg-card" />
                      <Skeleton className="h-8 w-full rounded-sm bg-card" />
                    </div>
                  ) : eventQuery.error ? (
                    <div
                      role="alert"
                      className="flex items-center justify-between gap-3 border-t border-destructive/60 py-4 text-xs text-destructive"
                    >
                      <span>{eventQuery.error.message}</span>
                      <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        disabled={eventQuery.isFetching}
                        aria-busy={eventQuery.isFetching}
                        onClick={() => void eventQuery.refetch()}
                      >
                        {eventQuery.isFetching && (
                          <Loader2 className="size-4 animate-spin" />
                        )}{" "}
                        Retry
                      </Button>
                    </div>
                  ) : event ? (
                    <dl className="space-y-3 pt-2">
                      <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                        <dt className="text-muted-foreground">Status</dt>
                        <dd className="text-sm text-foreground">
                          {event.phase === "ACTIVE"
                            ? "Open"
                            : event.phase === "UPCOMING"
                              ? "Upcoming"
                              : "Ended"}
                        </dd>
                      </div>
                      <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                        <dt className="text-muted-foreground">Closes</dt>
                        <dd className="text-sm text-foreground tabular-nums">
                          {formatEventDate(event.endAt, event.timezone)}
                        </dd>
                      </div>
                      <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                        <dt className="text-muted-foreground">Showcase</dt>
                        <dd className="text-sm text-foreground tabular-nums">
                          {formatEventDate(
                            event.showcaseReleaseAt,
                            event.timezone,
                          )}
                        </dd>
                      </div>
                      <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                        <dt className="text-muted-foreground">Team size</dt>
                        <dd className="text-sm text-foreground tabular-nums">
                          {event.minTeamSize}–{event.maxTeamSize} builders
                        </dd>
                      </div>
                    </dl>
                  ) : (
                    <p className="border-t border-border py-4 text-sm text-muted-foreground">
                      Event settings have not been configured yet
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

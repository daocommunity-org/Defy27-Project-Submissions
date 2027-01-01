"use client";

import Link from "next/link";
import { ArrowRight, Download, Loader2 } from "lucide-react";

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
  const exportError = exportTeams.error ?? exportProjects.error;

  return (
    <div>
      <PageHeader
        index="01"
        title="Overview"
        description="Live event metrics, track activity, and quick exports"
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
              <span>Export teams CSV</span>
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
              <span>Export projects CSV</span>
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
          <div className="space-y-8 py-8" aria-busy="true" aria-label="Loading metrics">
            <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
              {[0, 1, 2, 3].map((i) => (
                <Skeleton key={i} className="h-24 w-full rounded-sm bg-card" />
              ))}
            </div>
            <Skeleton className="h-64 w-full rounded-sm bg-card" />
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
            <section
              aria-label="Key metrics"
              className="grid divide-y divide-border border-b border-border sm:grid-cols-2 sm:divide-x lg:grid-cols-4 lg:divide-y-0"
            >
              <div className="py-6 sm:pr-6">
                <p className="text-xs text-muted-foreground">Active access</p>
                <p className="mt-2 font-mono text-3xl font-medium text-foreground tabular-nums">
                  {stats.allowlist.totalActive}
                </p>
                <p className="mt-1 font-mono text-xs text-muted-foreground tabular-nums">
                  {stats.allowlist.totalRegistered} signed in ·{" "}
                  {stats.allowlist.totalRevoked} revoked
                </p>
              </div>

              <div className="py-6 sm:pl-6 lg:px-6">
                <p className="text-xs text-muted-foreground">Teams</p>
                <p className="mt-2 font-mono text-3xl font-medium text-foreground tabular-nums">
                  {stats.teams.totalTeams}
                </p>
                <p className="mt-1 font-mono text-xs text-muted-foreground tabular-nums">
                  {stats.teams.validSizeTeams} valid size ·{" "}
                  {stats.teams.totalMembers} builders
                </p>
              </div>

              <div className="py-6 sm:pr-6 lg:px-6">
                <p className="text-xs text-muted-foreground">
                  Submitted projects
                </p>
                <p className="mt-2 font-mono text-3xl font-medium text-primary tabular-nums">
                  {stats.projects.submitted}
                </p>
                <p className="mt-1 font-mono text-xs text-muted-foreground tabular-nums">
                  {stats.projects.draft} drafts · {stats.projects.disqualified}{" "}
                  removed
                </p>
              </div>

              <div className="py-6 sm:pl-6">
                <p className="text-xs text-muted-foreground">Awards assigned</p>
                <p className="mt-2 font-mono text-3xl font-medium text-foreground tabular-nums">
                  {stats.projects.totalAwards}
                </p>
                <p className="mt-1 font-mono text-xs text-muted-foreground tabular-nums">
                  Across {stats.projects.byTrack.length}{" "}
                  {stats.projects.byTrack.length === 1 ? "track" : "tracks"}
                </p>
              </div>
            </section>

            <section className="grid divide-y divide-border lg:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)] lg:divide-x lg:divide-y-0">
              <div className="py-8 lg:pr-8">
                <div className="flex items-center justify-between pb-4">
                  <h2 className="text-sm font-medium text-foreground">
                    Submitted projects by track
                  </h2>
                  {isAdmin && (
                    <Link
                      href="/admin/tracks"
                      className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                    >
                      <span>Manage tracks</span>
                      <ArrowRight
                        className="size-3.5"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                    </Link>
                  )}
                </div>

                {stats.projects.byTrack.length === 0 ? (
                  <p className="border-t border-border py-6 text-sm text-muted-foreground">
                    No tracks configured yet
                  </p>
                ) : (
                  <div className="border-t border-border">
                    {stats.projects.byTrack.map((track) => (
                      <div
                        key={track.trackId}
                        className="flex items-center justify-between gap-4 border-b border-border py-3 text-sm"
                      >
                        <div className="flex min-w-0 items-center gap-3">
                          <span className="truncate font-medium text-foreground">
                            {track.trackName}
                          </span>
                          <span className="shrink-0 font-mono text-[11px] text-muted-foreground">
                            {track.trackKind === "MAIN" ? "Main" : "Sponsor"}
                          </span>
                        </div>
                        <span className="font-mono text-sm text-foreground tabular-nums">
                          {track.submittedCount}
                        </span>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              <div className="space-y-8 py-8 lg:pl-8">
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <h2 className="text-sm font-medium text-foreground">
                      Access breakdown
                    </h2>
                    <Link
                      href={accessHref}
                      className="inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors hover:text-primary"
                    >
                      <span>Manage access</span>
                      <ArrowRight
                        className="size-3.5"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                    </Link>
                  </div>
                  <dl className="border-t border-border">
                    <div className="flex items-center justify-between border-b border-border py-3 text-sm">
                      <dt className="text-muted-foreground">Participants</dt>
                      <dd className="font-mono text-xs text-foreground tabular-nums">
                        {stats.allowlist.participant.active} active ·{" "}
                        {stats.allowlist.participant.registered} signed in
                      </dd>
                    </div>
                    <div className="flex items-center justify-between border-b border-border py-3 text-sm">
                      <dt className="text-muted-foreground">Sponsors</dt>
                      <dd className="font-mono text-xs text-foreground tabular-nums">
                        {stats.allowlist.sponsor.active} active ·{" "}
                        {stats.allowlist.sponsor.registered} signed in
                      </dd>
                    </div>
                    {stats.allowlist.oc && (
                      <div className="flex items-center justify-between border-b border-border py-3 text-sm">
                        <dt className="text-muted-foreground">Organizers</dt>
                        <dd className="font-mono text-xs text-foreground tabular-nums">
                          {stats.allowlist.oc.active} active ·{" "}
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
                        <ArrowRight
                          className="size-3.5"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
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
                        onClick={() => void eventQuery.refetch()}
                      >
                        Retry
                      </Button>
                    </div>
                  ) : event ? (
                    <dl className="border-t border-border">
                      <div className="flex items-center justify-between border-b border-border py-3 text-sm">
                        <dt className="text-muted-foreground">Status</dt>
                        <dd className="font-mono text-xs text-foreground">
                          {event.phase === "ACTIVE"
                            ? "Open"
                            : event.phase === "UPCOMING"
                              ? "Upcoming"
                              : "Ended"}
                        </dd>
                      </div>
                      <div className="flex items-center justify-between border-b border-border py-3 text-sm">
                        <dt className="text-muted-foreground">Closes</dt>
                        <dd className="font-mono text-xs text-foreground tabular-nums">
                          {formatEventDate(event.endAt, event.timezone)}
                        </dd>
                      </div>
                      <div className="flex items-center justify-between border-b border-border py-3 text-sm">
                        <dt className="text-muted-foreground">Showcase</dt>
                        <dd className="font-mono text-xs text-foreground tabular-nums">
                          {formatEventDate(
                            event.showcaseReleaseAt,
                            event.timezone,
                          )}
                        </dd>
                      </div>
                      <div className="flex items-center justify-between border-b border-border py-3 text-sm">
                        <dt className="text-muted-foreground">Team size</dt>
                        <dd className="font-mono text-xs text-foreground tabular-nums">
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

"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { useQueryClient } from "@tanstack/react-query";
import { ArrowRight, Check, Clock, Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { Button, buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { useMyProject } from "@/hooks/queries/use-my-project";
import { useMyTeam } from "@/hooks/queries/use-my-team";
import { formatCountdown, formatEventDate } from "@/lib/event-format";
import { queryKeys } from "@/lib/query/keys";
import {
  countCompletedCoreItems,
  describeMissingField,
  TOTAL_CORE_REQUIRED_ITEMS,
} from "@/lib/projects/completion-labels";
import { cn } from "@/lib/utils";
import type { EventSettingsDto } from "@/types/api/event";

function useServerCountdown(
  event: EventSettingsDto | null | undefined,
  fetchedAtMs: number,
) {
  const queryClient = useQueryClient();
  const [nowMs, setNowMs] = useState<number | null>(null);
  const lastPhaseRef = useRef<string | null>(null);

  useEffect(() => {
    if (!event) return;
    const immediate = window.setTimeout(() => setNowMs(Date.now()), 0);
    const timer = window.setInterval(() => setNowMs(Date.now()), 1000);
    return () => {
      window.clearTimeout(immediate);
      window.clearInterval(timer);
    };
  }, [event]);

  const serverMs = event ? Date.parse(event.serverNow) : Number.NaN;
  const startMs = event ? Date.parse(event.startAt) : Number.NaN;
  const endMs = event ? Date.parse(event.endAt) : Number.NaN;
  const offsetMs =
    !Number.isNaN(serverMs) && fetchedAtMs > 0 ? serverMs - fetchedAtMs : 0;
  const authoritativeNow = nowMs !== null ? nowMs + offsetMs : Number.NaN;
  const derivedPhase =
    !Number.isNaN(authoritativeNow) &&
    !Number.isNaN(startMs) &&
    !Number.isNaN(endMs)
      ? authoritativeNow < startMs
        ? "UPCOMING"
        : authoritativeNow < endMs
          ? "ACTIVE"
          : "ENDED"
      : null;

  useEffect(() => {
    if (!event || !derivedPhase) return;
    if (
      lastPhaseRef.current &&
      lastPhaseRef.current !== derivedPhase &&
      derivedPhase !== event.phase
    ) {
      void queryClient.invalidateQueries({ queryKey: queryKeys.event.detail() });
    }
    lastPhaseRef.current = derivedPhase;
  }, [derivedPhase, event, queryClient]);

  if (
    !event ||
    nowMs === null ||
    Number.isNaN(startMs) ||
    Number.isNaN(endMs)
  ) {
    return null;
  }

  if (authoritativeNow < startMs) {
    return {
      label: "Opens in",
      phaseLabel: "Upcoming",
      value: formatCountdown(startMs - authoritativeNow),
      isOpen: false,
    };
  }
  if (authoritativeNow < endMs) {
    return {
      label: "Time remaining",
      phaseLabel: "Submissions open",
      value: formatCountdown(endMs - authoritativeNow),
      isOpen: true,
    };
  }
  return {
    label: "Closed",
    phaseLabel: "Submissions closed",
    value: formatEventDate(event.endAt, event.timezone),
    isOpen: false,
  };
}

export function OverviewView() {
  const eventQuery = useEvent();
  const teamQuery = useMyTeam();
  const projectQuery = useMyProject(Boolean(teamQuery.data));

  const event = eventQuery.data;
  const team = teamQuery.data;
  const project = projectQuery.data;
  const countdown = useServerCountdown(event, eventQuery.dataUpdatedAt);

  const isLoading = eventQuery.isPending || teamQuery.isPending;
  const hasError = eventQuery.error || teamQuery.error || projectQuery.error;

  const retryAll = () => {
    void eventQuery.refetch();
    void teamQuery.refetch();
    if (team) void projectQuery.refetch();
  };

  const completedCore = project
    ? countCompletedCoreItems(project.completion.missingFields)
    : 0;
  const progressPct = Math.round(
    (completedCore / TOTAL_CORE_REQUIRED_ITEMS) * 100,
  );

  return (
    <div>
      <PageHeader
        index="01"
        title="Overview"
        description="Track your team status, submission deadline, and readiness checklist"
        actions={
          <Link
            href={team ? "/participant/project" : "/participant/team"}
            className={cn(
              buttonVariants({ size: "sm" }),
              "shadow-[3px_3px_0_0_var(--accent)] active:translate-x-[1px] active:translate-y-[1px]",
            )}
          >
            <span>{team ? "Open project" : "Set up team"}</span>
            <ArrowRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
          </Link>
        }
      />

      <main className="mx-auto w-full max-w-6xl px-6 sm:px-10">
        {hasError && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 py-4 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">{hasError.message}</p>
            <Button
              variant="outline"
              size="sm"
              disabled={
                eventQuery.isFetching ||
                teamQuery.isFetching ||
                projectQuery.isFetching
              }
              aria-busy={
                eventQuery.isFetching ||
                teamQuery.isFetching ||
                projectQuery.isFetching
              }
              onClick={retryAll}
            >
              {(eventQuery.isFetching ||
                teamQuery.isFetching ||
                projectQuery.isFetching) && (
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

        <section
          aria-labelledby="deadline-heading"
          className="border-b border-border bg-retro-grid py-7"
        >
          <h2 id="deadline-heading" className="sr-only">
            Event deadline
          </h2>
          {isLoading ? (
            <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
              <div className="space-y-2">
                <Skeleton className="h-3 w-28 rounded-sm bg-card" />
                <Skeleton className="h-8 w-52 rounded-sm bg-card" />
              </div>
              <div className="space-y-2 sm:text-right">
                <Skeleton className="h-3 w-24 rounded-sm bg-card sm:ml-auto" />
                <Skeleton className="h-4 w-44 rounded-sm bg-card" />
              </div>
            </div>
          ) : event ? (
            <div className="flex flex-col gap-6 sm:flex-row sm:items-end sm:justify-between">
              <div className="space-y-2">
                <div className="flex items-center gap-2 text-xs text-muted-foreground">
                  <Clock className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
                  <span>{countdown?.phaseLabel ?? "Event schedule"}</span>
                  <span className="font-mono text-muted-foreground">·</span>
                  <span>{countdown?.label ?? "Deadline"}</span>
                </div>
                <p className="font-mono text-3xl font-medium tracking-tight text-foreground tabular-nums">
                  {countdown?.value ?? formatEventDate(event.endAt, event.timezone)}
                </p>
              </div>
              <dl className="grid grid-cols-2 gap-8 text-sm sm:text-right">
                <div>
                  <dt className="text-xs text-muted-foreground">Deadline</dt>
                  <dd className="mt-1 font-mono text-xs text-foreground tabular-nums">
                    {formatEventDate(event.endAt, event.timezone)}
                  </dd>
                </div>
                <div>
                  <dt className="text-xs text-muted-foreground">Team size</dt>
                  <dd className="mt-1 font-mono text-xs text-foreground tabular-nums">
                    {event.minTeamSize}–{event.maxTeamSize} builders
                  </dd>
                </div>
              </dl>
            </div>
          ) : (
            <p className="text-sm text-muted-foreground">
              The event schedule has not been published yet
            </p>
          )}
        </section>

        <section className="grid divide-y divide-border border-b border-border md:grid-cols-2 md:divide-x md:divide-y-0">
          <article className="flex flex-col justify-between py-7 md:pr-8">
            {teamQuery.isPending ? (
              <div className="space-y-4">
                <Skeleton className="h-3 w-16 rounded-sm bg-card" />
                <Skeleton className="h-6 w-40 rounded-sm bg-card" />
                <Skeleton className="h-4 w-56 rounded-sm bg-card" />
                <Skeleton className="h-9 w-32 rounded-sm bg-card" />
              </div>
            ) : team ? (
              <div className="flex h-full flex-col justify-between gap-6">
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <span className="font-mono text-xs text-muted-foreground tabular-nums">
                      [01] Team
                    </span>
                    <span
                      className={cn(
                        "font-mono text-xs tabular-nums",
                        team.meetsMinSize ? "text-primary" : "text-warning",
                      )}
                    >
                      {team.memberCount}/{team.maxTeamSize} members
                    </span>
                  </div>
                  <div>
                    <h2 className="text-xl font-medium text-foreground">
                      {team.name}
                    </h2>
                    <p className="mt-1 text-sm text-muted-foreground">
                      {team.meetsMinSize
                        ? "Your team meets the size requirement for submission"
                        : `Add at least ${Math.max(1, team.minTeamSize - team.memberCount)} more member${team.minTeamSize - team.memberCount === 1 ? "" : "s"} before submitting`}
                    </p>
                  </div>
                </div>
                <div>
                  <Link
                    href="/participant/team"
                    className="inline-flex items-center gap-1.5 text-sm font-medium text-foreground transition-colors hover:text-primary"
                  >
                    <span>Manage team</span>
                    <ArrowRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
                  </Link>
                </div>
              </div>
            ) : (
              <div className="flex h-full flex-col justify-between gap-6">
                <div className="space-y-3">
                  <span className="font-mono text-xs text-muted-foreground tabular-nums">
                    [01] Team
                  </span>
                  <div>
                    <h2 className="text-xl font-medium text-foreground">
                      No team yet
                    </h2>
                    <p className="mt-1 text-sm text-muted-foreground">
                      Create a new team or join an existing one with an invite code to start your project
                    </p>
                  </div>
                </div>
                <div>
                  <Link
                    href="/participant/team"
                    className={cn(buttonVariants({ variant: "outline", size: "sm" }))}
                  >
                    <span>Create or join team</span>
                    <ArrowRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
                  </Link>
                </div>
              </div>
            )}
          </article>

          <article className="flex flex-col justify-between py-7 md:pl-8">
            {teamQuery.isPending || (team && projectQuery.isPending) ? (
              <div className="space-y-4">
                <Skeleton className="h-3 w-20 rounded-sm bg-card" />
                <Skeleton className="h-6 w-44 rounded-sm bg-card" />
                <Skeleton className="h-2 w-full rounded-sm bg-card" />
                <Skeleton className="h-9 w-36 rounded-sm bg-card" />
              </div>
            ) : project ? (
              <div className="flex h-full flex-col justify-between gap-6">
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <span className="font-mono text-xs text-muted-foreground tabular-nums">
                      [02] Project
                    </span>
                    <span
                      className={cn(
                        "font-mono text-xs",
                        project.status === "SUBMITTED"
                          ? "text-primary"
                          : project.status === "DISQUALIFIED"
                            ? "text-destructive"
                            : "text-muted-foreground",
                      )}
                    >
                      {project.status === "SUBMITTED"
                        ? "Submitted"
                        : project.status === "DISQUALIFIED"
                          ? "Removed"
                          : "Draft"}
                    </span>
                  </div>
                  <div>
                    <h2 className="text-xl font-medium text-foreground">
                      {project.name?.trim() || "Untitled project"}
                    </h2>
                    <p className="mt-1 text-sm text-muted-foreground">
                      {project.status === "SUBMITTED"
                        ? event?.submissionsOpen
                          ? "Submitted — you can still refine details until the deadline"
                          : "Your submission is locked in for review"
                        : project.completion.readyToSubmit
                          ? "Every required field is complete and ready to submit"
                          : `${completedCore} of ${TOTAL_CORE_REQUIRED_ITEMS} core requirements complete`}
                    </p>
                  </div>
                  {project.status === "DRAFT" && (
                    <div className="space-y-2 pt-1">
                      <div
                        className="h-1 w-full overflow-hidden rounded-sm bg-card"
                        role="progressbar"
                        aria-valuenow={progressPct}
                        aria-valuemin={0}
                        aria-valuemax={100}
                      >
                        <div
                          className="h-full origin-left bg-primary transition-[transform] duration-200"
                          style={{ transform: `scaleX(${progressPct / 100})` }}
                        />
                      </div>
                      {project.completion.missingFields.length > 0 && (
                        <p className="text-xs text-muted-foreground">
                          Next up:{" "}
                          {describeMissingField(project.completion.missingFields[0]).label}
                        </p>
                      )}
                    </div>
                  )}
                </div>
                <div>
                  <Link
                    href="/participant/project"
                    className="inline-flex items-center gap-1.5 text-sm font-medium text-foreground transition-colors hover:text-primary"
                  >
                    <span>
                      {project.status === "SUBMITTED"
                        ? event?.submissionsOpen
                          ? "Edit submission"
                          : "View submission"
                        : "Continue draft"}
                    </span>
                    <ArrowRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
                  </Link>
                </div>
              </div>
            ) : (
              <div className="flex h-full flex-col justify-between gap-6">
                <div className="space-y-3">
                  <span className="font-mono text-xs text-muted-foreground tabular-nums">
                    [02] Project
                  </span>
                  <div>
                    <h2 className="text-xl font-medium text-foreground">
                      {team ? "Ready to start your draft" : "Start after joining a team"}
                    </h2>
                    <p className="mt-1 text-sm text-muted-foreground">
                      {team
                        ? "Save progress step by step and submit once your team is ready"
                        : "Projects belong to a team, so create or join one first"}
                    </p>
                  </div>
                </div>
                <div>
                  {team ? (
                    <Link
                      href="/participant/project"
                      className={cn(buttonVariants({ variant: "outline", size: "sm" }))}
                    >
                      <span>Start project draft</span>
                      <ArrowRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
                    </Link>
                  ) : (
                    <span className="text-xs text-muted-foreground">
                      Waiting for team setup
                    </span>
                  )}
                </div>
              </div>
            )}
          </article>
        </section>

        {project && project.status === "DRAFT" && (
          <section aria-labelledby="checklist-heading" className="space-y-3 py-8">
            <div className="flex items-center justify-between">
              <h2
                id="checklist-heading"
                className="text-sm font-medium text-foreground"
              >
                Submission checklist
              </h2>
              <span className="font-mono text-xs text-muted-foreground tabular-nums">
                {project.completion.missingFields.length === 0
                  ? "Ready"
                  : `${project.completion.missingFields.length} remaining`}
              </span>
            </div>
            <div className="border-t border-border">
              {project.completion.missingFields.length === 0 ? (
                <div className="flex items-center gap-2 border-b border-border py-4 text-sm text-primary">
                  <Check className="size-4" strokeWidth={1.5} aria-hidden="true" />
                  <span>All required fields are filled out</span>
                </div>
              ) : (
                project.completion.missingFields.slice(0, 6).map((field) => {
                  const info = describeMissingField(field);
                  return (
                    <div
                      key={field}
                      className="flex items-center justify-between border-b border-border py-3 text-sm"
                    >
                      <span className="text-foreground">{info.label}</span>
                      <Link
                        href={`/participant/project?step=${info.step}`}
                        className="font-mono text-xs text-muted-foreground transition-colors hover:text-primary"
                      >
                        Go
                      </Link>
                    </div>
                  );
                })
              )}
            </div>
          </section>
        )}

        {event?.rulesMarkdown?.trim() && (
          <section aria-labelledby="rules-heading" className="space-y-3 border-t border-border py-8">
            <div className="flex items-baseline justify-between gap-4">
              <h2
                id="rules-heading"
                className="text-sm font-medium text-foreground"
              >
                Event rules
              </h2>
              <span className="font-mono text-xs text-muted-foreground tabular-nums">
                v{event.rulesVersion}
              </span>
            </div>
            <div className="max-w-3xl whitespace-pre-wrap text-sm leading-relaxed text-muted-foreground">
              {event.rulesMarkdown}
            </div>
          </section>
        )}
      </main>
    </div>
  );
}

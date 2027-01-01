"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { useQueryClient } from "@tanstack/react-query";
import {
  Check,
  Clock,
  Loader2,
  Pencil,
  ImageIcon,
  Video,
  CodeXml,
  FileText,
  Users,
  ChevronDown,
  Crown,
} from "lucide-react";

import { OverviewLoading } from "@/components/layout/overview-loading";
import { Button } from "@/components/ui/button";
import { getInitials } from "@/lib/url";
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
      void queryClient.invalidateQueries({
        queryKey: queryKeys.event.detail(),
      });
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

  const draft = project?.status === "DRAFT";
  const missing = project?.completion.missingFields ?? [];
  const pending = isLoading || (Boolean(team) && projectQuery.isPending);
  const title = project
    ? project.name?.trim() || "Untitled project"
    : team
      ? team.name
      : "Find your team";
  const open = event?.submissionsOpen;
  const action =
    !open && !project
      ? team
        ? "View project setup"
        : "View team setup"
      : !team
        ? "Create or join a team"
        : !project
          ? "Start a project"
          : !open || project.status === "DISQUALIFIED"
            ? "View project"
            : draft
              ? project.completion.readyToSubmit
                ? "Review draft"
                : "Continue draft"
              : "Edit submission";
  return (
    <main>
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
      {!hasError &&
        (pending ? (
          <OverviewLoading />
        ) : (
          <>
            <header className="vista">
              <div className="vista-status">
                <span className="size-2 rounded-full bg-current" />
                {project
                  ? draft
                    ? "Project draft"
                    : project.status === "SUBMITTED"
                      ? "Submitted"
                      : "Removed"
                  : "Team workspace"}
              </div>
              <h1 className={title.length > 22 ? "long-title" : undefined}>
                {title}
              </h1>
              <p>
                {!team
                  ? "Create a team or join one with an invite code"
                  : !project
                    ? "Start a shared draft for your team"
                    : project.status === "DISQUALIFIED"
                      ? "This project has been removed from consideration"
                      : !open
                        ? "Your project is read-only"
                        : !draft
                          ? "You can still edit your submission until the deadline"
                          : project.tagline?.trim() ||
                            "Finish your project details and review your submission"}
              </p>
              <div className="vista-actions">
                <Link
                  className="public-action action-lime"
                  href={
                    !team
                      ? "/participant/team"
                      : draft && project.completion.readyToSubmit && open
                        ? "/participant/project?step=review"
                        : "/participant/project"
                  }
                >
                  {action}
                </Link>
                {countdown && (
                  <div className="flex items-center gap-3 text-sm">
                    <Clock
                      className="size-4 text-muted-foreground"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                    <div>
                      <span className="block text-xs text-muted-foreground">
                        {countdown.label}
                      </span>
                      <span className="font-medium tabular-nums">
                        {countdown.value}
                      </span>
                    </div>
                  </div>
                )}
              </div>
            </header>
            <div className="overview-columns">
              <section>
                {draft ? (
                  <>
                    <div className="flex items-center gap-5">
                      <div
                        className="completion-dial"
                        role="progressbar"
                        aria-label="Core requirements"
                        aria-valuenow={progressPct}
                        aria-valuemin={0}
                        aria-valuemax={100}
                      >
                        <svg viewBox="0 0 80 80" aria-hidden="true">
                          {Array.from(
                            { length: TOTAL_CORE_REQUIRED_ITEMS },
                            (_, i) => (
                              <circle
                                key={i}
                                cx="40"
                                cy="40"
                                r="35"
                                pathLength={TOTAL_CORE_REQUIRED_ITEMS}
                                strokeDasharray={`0.86 ${TOTAL_CORE_REQUIRED_ITEMS - 0.86}`}
                                transform={`rotate(${-88 + (i * 360) / TOTAL_CORE_REQUIRED_ITEMS} 40 40)`}
                                className={
                                  i < completedCore
                                    ? "text-primary"
                                    : "text-foreground/15"
                                }
                              />
                            ),
                          )}
                        </svg>
                        <span>{progressPct}%</span>
                      </div>
                      <div>
                        <h2>Submission checklist</h2>
                        <p className="mt-1 text-sm text-muted-foreground">
                          {completedCore} of {TOTAL_CORE_REQUIRED_ITEMS} core
                          requirements complete
                        </p>
                      </div>
                    </div>
                    {missing.length === 0 ? (
                      <p className="mt-6 flex items-center gap-2 text-primary">
                        <Check
                          className="size-4"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                        All required fields are complete
                      </p>
                    ) : (
                      <ul className="tasks">
                        {missing.map((field) => {
                          const info = describeMissingField(field);
                          const Icon =
                            field === "demoVideoUrl"
                              ? Video
                              : info.step === "media"
                                ? ImageIcon
                                : info.step === "track" || info.step === "tech"
                                  ? CodeXml
                                  : FileText;
                          return (
                            <li key={field}>
                              <Link
                                href={`/participant/project?step=${info.step}`}
                              >
                                <Icon aria-hidden="true" />
                                <span>{info.label}</span>
                                {open && <Pencil aria-hidden="true" />}
                              </Link>
                            </li>
                          );
                        })}
                      </ul>
                    )}
                  </>
                ) : (
                  <>
                    <h2>
                      {project ? "Submission details" : "Team requirements"}
                    </h2>
                    <p className="mt-3 text-muted-foreground">
                      {project
                        ? project.tagline
                        : event
                          ? `Teams need ${event.minTeamSize}–${event.maxTeamSize} members to submit a project`
                          : "The event schedule has not been published yet"}
                    </p>
                    {!team && (
                      <div className="mt-6 flex flex-wrap items-center gap-3 text-sm">
                        <Users
                          aria-hidden="true"
                          strokeWidth={1.5}
                          className="size-4 text-primary"
                        />
                        Already have a code?{" "}
                        <Link
                          className="text-primary hover:underline"
                          href="/participant/team"
                        >
                          Join a team
                        </Link>
                      </div>
                    )}
                  </>
                )}
                {event?.rulesMarkdown?.trim() && (
                  <details className="group mt-8">
                    <summary className="flex cursor-pointer list-none items-center gap-3 font-medium">
                      Event rules
                      <ChevronDown
                        aria-hidden="true"
                        strokeWidth={1.5}
                        className="size-4 transition-transform group-open:rotate-180"
                      />
                    </summary>
                    <p className="mt-4 whitespace-pre-wrap text-sm text-muted-foreground">
                      {event.rulesMarkdown}
                    </p>
                  </details>
                )}
              </section>
              <aside className="space-y-10">
                {team && (
                  <section>
                    <div className="flex flex-wrap items-center justify-between gap-3">
                      <h2>{team.name}</h2>
                      <Link
                        className="text-sm font-medium text-primary hover:underline"
                        href="/participant/team"
                      >
                        Manage team
                      </Link>
                    </div>
                    <p className="mt-2 text-sm text-muted-foreground tabular-nums">
                      {team.memberCount} of {team.maxTeamSize} members
                      {!team.meetsMinSize &&
                        ` · ${team.minTeamSize - team.memberCount} more needed`}
                    </p>
                    <ul className="mt-5 space-y-4">
                      {team.members.map((m) => (
                        <li
                          key={m.userId}
                          className="flex items-center gap-3 text-sm font-medium"
                        >
                          <span className="grid size-10 shrink-0 place-items-center rounded-full bg-secondary font-medium text-primary">
                            {getInitials(m.displayName)}
                          </span>
                          <span className="truncate">{m.displayName}</span>
                          {m.isLeader && (
                            <Crown
                              className="size-4 shrink-0 text-primary"
                              strokeWidth={1.5}
                              aria-label="Team leader"
                            />
                          )}
                        </li>
                      ))}
                    </ul>
                  </section>
                )}
                {event && (
                  <section>
                    <h2>Deadline</h2>
                    <p className="mt-2 text-sm text-muted-foreground">
                      {formatEventDate(event.endAt, event.timezone)} (
                      {event.timezone})
                    </p>
                  </section>
                )}
              </aside>
            </div>
          </>
        ))}
    </main>
  );
}

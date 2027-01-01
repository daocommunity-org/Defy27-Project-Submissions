"use client";

import { Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { TeamOnboarding } from "@/components/teams/team-onboarding";
import { TeamWorkspace } from "@/components/teams/team-workspace";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { useMe } from "@/hooks/queries/use-me";
import { useMyProject } from "@/hooks/queries/use-my-project";
import { useMyTeam } from "@/hooks/queries/use-my-team";

export function TeamView() {
  const meQuery = useMe();
  const eventQuery = useEvent();
  const teamQuery = useMyTeam();
  const projectQuery = useMyProject(Boolean(teamQuery.data));

  const isLoading =
    meQuery.isPending || eventQuery.isPending || teamQuery.isPending;
  const error = teamQuery.error ?? eventQuery.error;
  const submissionsOpen = eventQuery.data?.submissionsOpen ?? false;
  const hasSubmittedProject =
    projectQuery.data?.status === "SUBMITTED" ||
    (projectQuery.data?.status === "DISQUALIFIED" &&
      projectQuery.data.submittedAt !== null);

  return (
    <div>
      <PageHeader
        title={teamQuery.data?.name || "Your team"}
        description={
          teamQuery.data
            ? `${teamQuery.data.memberCount} of ${teamQuery.data.maxTeamSize} members. At least ${teamQuery.data.minTeamSize} required to submit`
            : "Start a new team or use an invite code"
        }
      />

      <main className="w-full space-y-8 px-6 py-8 sm:px-8">
        {isLoading && (
          <div
            className="grid gap-6 md:grid-cols-2"
            aria-busy="true"
            aria-label="Loading team"
          >
            {[0, 1].map((index) => (
              <div key={index} className="pane space-y-5">
                <Skeleton className="h-4 w-24" />
                <Skeleton className="h-7 w-48" />
                <Skeleton className="h-11 w-full" />
                <Skeleton className="h-10 w-32" />
              </div>
            ))}
          </div>
        )}

        {!isLoading && error && (
          <div
            role="alert"
            className="glass-surface flex flex-col gap-3 rounded-2xl border-destructive/40 p-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">{error.message}</p>
            <Button
              variant="outline"
              size="sm"
              disabled={teamQuery.isFetching || eventQuery.isFetching}
              aria-busy={teamQuery.isFetching || eventQuery.isFetching}
              onClick={() => {
                void teamQuery.refetch();
                void eventQuery.refetch();
              }}
            >
              {(teamQuery.isFetching || eventQuery.isFetching) && (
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

        {!isLoading && !error && !teamQuery.data && (
          <TeamOnboarding
            submissionsOpen={submissionsOpen}
            minTeamSize={eventQuery.data?.minTeamSize}
            maxTeamSize={eventQuery.data?.maxTeamSize}
          />
        )}

        {!isLoading && !error && teamQuery.data && meQuery.data && (
          <TeamWorkspace
            team={teamQuery.data}
            currentUserId={meQuery.data.user.id}
            submissionsOpen={submissionsOpen}
            hasSubmittedProject={hasSubmittedProject}
          />
        )}
      </main>
    </div>
  );
}

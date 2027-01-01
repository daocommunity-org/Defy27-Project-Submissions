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
        index="02"
        title="Team"
        description="Build your squad, manage your roster, and share your invite code"
      />

      <main className="mx-auto w-full max-w-6xl space-y-8 px-6 py-8 sm:px-10">
        {isLoading && (
          <div
            className="grid gap-6 md:grid-cols-2"
            aria-busy="true"
            aria-label="Loading team"
          >
            <Skeleton className="h-48 w-full rounded-sm bg-card" />
            <Skeleton className="h-48 w-full rounded-sm bg-card" />
          </div>
        )}

        {!isLoading && error && (
          <div
            role="alert"
            className="flex flex-col gap-3 rounded-sm border border-destructive/60 bg-card p-6 sm:flex-row sm:items-center sm:justify-between"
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

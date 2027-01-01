"use client";

import { useState, type FormEvent } from "react";
import Link from "next/link";
import { ArrowRight, Loader2, Plus } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { ProjectWizard } from "@/components/projects/project-wizard";
import { Button, buttonVariants } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { useCreateProject } from "@/hooks/mutations/use-project-mutations";
import { useEvent } from "@/hooks/queries/use-event";
import { useMyProject } from "@/hooks/queries/use-my-project";
import { useMyTeam } from "@/hooks/queries/use-my-team";
import { useTracks } from "@/hooks/queries/use-tracks";
import { cn } from "@/lib/utils";

export function ProjectView() {
  const eventQuery = useEvent();
  const teamQuery = useMyTeam();
  const tracksQuery = useTracks();
  const projectQuery = useMyProject(Boolean(teamQuery.data));
  const createMutation = useCreateProject();

  const [initialName, setInitialName] = useState("");

  const isLoading =
    eventQuery.isPending ||
    teamQuery.isPending ||
    tracksQuery.isPending ||
    (Boolean(teamQuery.data) && projectQuery.isPending);

  const error =
    teamQuery.error ??
    eventQuery.error ??
    projectQuery.error ??
    tracksQuery.error;

  const submissionsOpen = eventQuery.data?.submissionsOpen ?? false;

  const handleCreateDraft = async (e: FormEvent) => {
    e.preventDefault();
    try {
      const trimmed = initialName.trim();
      await createMutation.mutateAsync(trimmed ? { name: trimmed } : {});
    } catch {
      // Displayed via createMutation.error
    }
  };

  return (
    <div>
      <PageHeader
        index="03"
        title="Project"
        description="Draft your submission step by step and submit before the deadline"
      />

      <main className="mx-auto w-full max-w-6xl space-y-8 px-6 py-8 sm:px-10">
        {isLoading && (
          <div
            className="grid gap-8 lg:grid-cols-[220px_minmax(0,1fr)]"
            aria-busy="true"
            aria-label="Loading project"
          >
            <div className="space-y-2">
              {[0, 1, 2, 3, 4, 5].map((row) => (
                <Skeleton key={row} className="h-10 w-full rounded-sm bg-card" />
              ))}
            </div>
            <Skeleton className="h-96 w-full rounded-sm bg-card" />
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
              disabled={
                projectQuery.isFetching ||
                teamQuery.isFetching ||
                eventQuery.isFetching ||
                tracksQuery.isFetching
              }
              aria-busy={
                projectQuery.isFetching ||
                teamQuery.isFetching ||
                eventQuery.isFetching ||
                tracksQuery.isFetching
              }
              onClick={() => {
                void eventQuery.refetch();
                void teamQuery.refetch();
                void tracksQuery.refetch();
                if (teamQuery.data) void projectQuery.refetch();
              }}
            >
              {(projectQuery.isFetching ||
                teamQuery.isFetching ||
                eventQuery.isFetching ||
                tracksQuery.isFetching) && (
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
          <div className="max-w-lg space-y-4 rounded-sm border border-border bg-card p-6">
            <h2 className="text-lg font-medium text-foreground">
              Join or create a team first
            </h2>
            <p className="text-sm text-muted-foreground">
              Every project belongs to a team. Head to the Team page to start one or join with an invite code.
            </p>
            <Link
              href="/participant/team"
              className={cn(
                buttonVariants({ size: "sm" }),
                "shadow-[3px_3px_0_0_var(--accent)] active:translate-x-[1px] active:translate-y-[1px]",
              )}
            >
              <span>Go to Team</span>
              <ArrowRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
            </Link>
          </div>
        )}

        {!isLoading && !error && teamQuery.data && !projectQuery.data && (
          <form
            onSubmit={handleCreateDraft}
            className="max-w-lg space-y-6 rounded-sm border border-border bg-card p-6"
          >
            <div className="space-y-1">
              <h2 className="text-lg font-medium text-foreground">
                Start your project draft
              </h2>
              <p className="text-sm text-muted-foreground">
                Create the shared workspace for {teamQuery.data.name}. You can rename and edit everything until you submit.
              </p>
            </div>

            {!submissionsOpen && (
              <p className="rounded-sm border border-warning/60 bg-background px-3 py-2 text-xs text-warning">
                Project creation is currently closed outside the event window
              </p>
            )}

            <div className="space-y-2">
              <Label htmlFor="initial-project-name">
                Working title{" "}
                <span className="font-normal text-muted-foreground">
                  (optional)
                </span>
              </Label>
              <Input
                id="initial-project-name"
                maxLength={80}
                disabled={!submissionsOpen || createMutation.isPending}
                value={initialName}
                placeholder="ZeroSlip Vault"
                onChange={(e) => setInitialName(e.target.value)}
              />
            </div>

            {createMutation.error && (
              <p role="alert" className="text-xs text-destructive">
                {createMutation.error.message}
              </p>
            )}

            <Button
              type="submit"
              disabled={!submissionsOpen || createMutation.isPending}
              aria-busy={createMutation.isPending}
              className="shadow-[3px_3px_0_0_var(--accent)] active:translate-x-[1px] active:translate-y-[1px]"
            >
              {createMutation.isPending ? (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              ) : (
                <Plus className="size-4" strokeWidth={1.5} aria-hidden="true" />
              )}
              <span>Create draft</span>
            </Button>
          </form>
        )}

        {!isLoading && !error && teamQuery.data && projectQuery.data && (
          <ProjectWizard
            key={projectQuery.data.id}
            project={projectQuery.data}
            team={teamQuery.data}
            tracks={tracksQuery.data?.items ?? []}
            submissionsOpen={submissionsOpen}
            onReloadLatest={async () => {
              const result = await projectQuery.refetch();
              return !result.isError;
            }}
          />
        )}
      </main>
    </div>
  );
}

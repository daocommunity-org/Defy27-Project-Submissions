"use client";

import { useState, type FormEvent } from "react";
import Link from "next/link";
import { Loader2, Plus } from "lucide-react";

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
  const tracksQuery = useTracks("MAIN");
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
        title={projectQuery.data?.name?.trim() || "Your submission"}
        description="Work on your draft together and review it before submitting"
      />

      <main className="w-full space-y-8 px-6 py-8 sm:px-8">
        {isLoading && (
          <div
            className="grid gap-8 lg:grid-cols-[220px_minmax(0,1fr)]"
            aria-busy="true"
            aria-label="Loading project"
          >
            <div className="steps">
              {[0, 1, 2, 3, 4, 5].map((row) => (
                <Skeleton
                  key={row}
                  className="h-10 w-full rounded-xl"
                />
              ))}
            </div>
            <div className="pane space-y-5">
              <Skeleton className="h-7 w-48" />
              <Skeleton className="h-4 w-3/4" />
              {[0, 1, 2, 3].map((row) => (
                <div key={row} className="space-y-2">
                  <Skeleton className="h-4 w-24" />
                  <Skeleton className="h-11 w-full" />
                </div>
              ))}
            </div>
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
          <div className="pane max-w-2xl space-y-5">
            <h2 className="text-lg font-medium text-foreground">
              Join or create a team first
            </h2>
            <p className="text-sm text-muted-foreground">
              Every project belongs to a team. Head to the Team page to start
              one or join with an invite code.
            </p>
            <Link
              href="/participant/team"
              className={cn(buttonVariants({ size: "sm" }))}
            >
              <span>Set up your team</span>
            </Link>
          </div>
        )}

        {!isLoading && !error && teamQuery.data && !projectQuery.data && (
          <form
            onSubmit={handleCreateDraft}
            className="pane max-w-2xl space-y-6"
          >
            <div className="space-y-1">
              <h2 className="text-lg font-medium text-foreground">
                Start your project draft
              </h2>
              <p className="text-sm text-muted-foreground">
                Create the shared workspace for {teamQuery.data.name}. You can
                rename and edit everything until you submit.
              </p>
            </div>

            {!submissionsOpen && (
              <p className="rounded-xl border border-warning/50 bg-background px-4 py-2.5 text-xs text-warning">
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
              const [projectRes, teamRes, eventRes] = await Promise.all([
                projectQuery.refetch(),
                teamQuery.refetch(),
                eventQuery.refetch(),
              ]);
              return !projectRes.isError && !teamRes.isError && !eventRes.isError;
            }}
          />
        )}
      </main>
    </div>
  );
}

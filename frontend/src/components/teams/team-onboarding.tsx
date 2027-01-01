"use client";

import { useState, type FormEvent } from "react";
import { Loader2, Plus, UserPlus } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useCreateTeam, useJoinTeam } from "@/hooks/mutations/use-team-mutations";

interface TeamOnboardingProps {
  submissionsOpen: boolean;
  minTeamSize?: number;
  maxTeamSize?: number;
}

export function TeamOnboarding({
  submissionsOpen,
  minTeamSize,
  maxTeamSize,
}: TeamOnboardingProps) {
  const createMutation = useCreateTeam();
  const joinMutation = useJoinTeam();
  const [teamName, setTeamName] = useState("");
  const [joinCode, setJoinCode] = useState("");

  const createFieldError = (path: string) =>
    createMutation.error?.fields.find((f) => f.path === path)?.message;
  const joinFieldError = (path: string) =>
    joinMutation.error?.fields.find((f) => f.path === path)?.message;

  const handleCreate = async (e: FormEvent) => {
    e.preventDefault();
    try {
      await createMutation.mutateAsync({ name: teamName.trim() });
    } catch {
      // Displayed inline via createMutation.error
    }
  };

  const handleJoin = async (e: FormEvent) => {
    e.preventDefault();
    try {
      await joinMutation.mutateAsync({ joinCode: joinCode.trim() });
    } catch {
      // Displayed inline via joinMutation.error
    }
  };

  return (
    <div className="space-y-6">
      {!submissionsOpen && (
        <div className="rounded-sm border border-warning/60 bg-card px-4 py-3 text-sm text-warning">
          Team creation and joining are currently closed outside the event window
        </div>
      )}

      {minTeamSize !== undefined && maxTeamSize !== undefined && (
        <p className="text-sm text-muted-foreground">
          Teams require{" "}
          <span className="font-mono text-foreground tabular-nums">
            {minTeamSize}–{maxTeamSize}
          </span>{" "}
          builders to submit a project
        </p>
      )}

      <div className="grid divide-y divide-border border-y border-border md:grid-cols-2 md:divide-x md:divide-y-0">
        <form
          onSubmit={handleCreate}
          className="flex flex-col justify-between space-y-6 py-7 md:pr-8"
        >
          <div className="space-y-4">
            <div className="space-y-1">
              <p className="font-mono text-xs text-muted-foreground tabular-nums">
                [01]
              </p>
              <h2 className="text-lg font-medium text-foreground">
                Create a team
              </h2>
              <p className="text-sm text-muted-foreground">
                Start a new team and share the invite code with your teammates
              </p>
            </div>

            <div className="space-y-2">
              <Label htmlFor="create-team-name">Team name</Label>
              <Input
                id="create-team-name"
                required
                maxLength={80}
                disabled={!submissionsOpen || createMutation.isPending}
                value={teamName}
                aria-invalid={Boolean(createFieldError("name"))}
                placeholder="Nightshift Builders"
                onChange={(e) => setTeamName(e.target.value)}
              />
              {createFieldError("name") && (
                <p role="alert" className="text-xs text-destructive">
                  {createFieldError("name")}
                </p>
              )}
            </div>
          </div>

          <div className="space-y-3 border-t border-border pt-4">
            {createMutation.error && (
              <p role="alert" className="text-xs text-destructive">
                {createMutation.error.message}
              </p>
            )}
            <Button
              type="submit"
              disabled={
                !submissionsOpen ||
                createMutation.isPending ||
                teamName.trim().length === 0
              }
              aria-busy={createMutation.isPending}
              className="w-full shadow-[3px_3px_0_0_var(--accent)] active:translate-x-[1px] active:translate-y-[1px] sm:w-auto"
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
              <span>Create team</span>
            </Button>
          </div>
        </form>

        <form
          onSubmit={handleJoin}
          className="flex flex-col justify-between space-y-6 py-7 md:pl-8"
        >
          <div className="space-y-4">
            <div className="space-y-1">
              <p className="font-mono text-xs text-muted-foreground tabular-nums">
                [02]
              </p>
              <h2 className="text-lg font-medium text-foreground">
                Join with code
              </h2>
              <p className="text-sm text-muted-foreground">
                Enter the invite code shared by your team leader
              </p>
            </div>

            <div className="space-y-2">
              <Label htmlFor="join-team-code">Invite code</Label>
              <Input
                id="join-team-code"
                required
                maxLength={32}
                disabled={!submissionsOpen || joinMutation.isPending}
                value={joinCode}
                aria-invalid={Boolean(joinFieldError("joinCode"))}
                placeholder="DEFY-XXXX"
                className="font-mono tabular-nums"
                onChange={(e) => setJoinCode(e.target.value)}
              />
              {joinFieldError("joinCode") && (
                <p role="alert" className="text-xs text-destructive">
                  {joinFieldError("joinCode")}
                </p>
              )}
            </div>
          </div>

          <div className="space-y-3 border-t border-border pt-4">
            {joinMutation.error && (
              <p role="alert" className="text-xs text-destructive">
                {joinMutation.error.message}
              </p>
            )}
            <Button
              type="submit"
              variant="outline"
              disabled={
                !submissionsOpen ||
                joinMutation.isPending ||
                joinCode.trim().length === 0
              }
              aria-busy={joinMutation.isPending}
              className="w-full sm:w-auto"
            >
              {joinMutation.isPending ? (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              ) : (
                <UserPlus
                  className="size-4"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Join team</span>
            </Button>
          </div>
        </form>
      </div>
    </div>
  );
}

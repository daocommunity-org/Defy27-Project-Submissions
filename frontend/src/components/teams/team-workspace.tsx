"use client";

import { useState, type FormEvent } from "react";
import {
  Check,
  Copy,
  ExternalLink,
  Loader2,
  RefreshCw,
  Trash2,
  UserMinus,
  UserRoundCheck,
} from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  useDisbandTeam,
  useLeaveTeam,
  useRemoveTeamMember,
  useUpdateTeam,
} from "@/hooks/mutations/use-team-mutations";
import { getInitials, safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";
import type { TeamDetailDto, TeamMemberDto } from "@/types/api/teams";

interface TeamWorkspaceProps {
  team: TeamDetailDto;
  currentUserId: string;
  submissionsOpen: boolean;
  hasSubmittedProject: boolean;
}

type ConfirmAction =
  | { kind: "rename"; nextName: string }
  | { kind: "leave" }
  | { kind: "disband" }
  | { kind: "rotate" }
  | { kind: "remove"; member: TeamMemberDto }
  | { kind: "transfer"; member: TeamMemberDto }
  | null;

export function TeamWorkspace({
  team,
  currentUserId,
  submissionsOpen,
  hasSubmittedProject,
}: TeamWorkspaceProps) {
  const isLeader = team.leaderId === currentUserId;
  const updateTeamMutation = useUpdateTeam(team.id);
  const removeMemberMutation = useRemoveTeamMember(team.id);
  const leaveTeamMutation = useLeaveTeam();
  const disbandTeamMutation = useDisbandTeam(team.id);

  const [nameDraft, setNameDraft] = useState<string | null>(null);
  const nameInput = nameDraft ?? team.name;
  const [copied, setCopied] = useState(false);
  const [nameSaved, setNameSaved] = useState(false);
  const [confirmAction, setConfirmAction] = useState<ConfirmAction>(null);
  const [confirmError, setConfirmError] = useState<string | null>(null);
  const [failedAvatars, setFailedAvatars] = useState<Record<string, boolean>>(
    {},
  );
  const [actionError, setActionError] = useState<string | null>(null);

  const isLocked = !submissionsOpen;
  const sizeGuardActive =
    hasSubmittedProject && team.memberCount <= team.minTeamSize;
  const anyBusy =
    updateTeamMutation.isPending ||
    removeMemberMutation.isPending ||
    leaveTeamMutation.isPending ||
    disbandTeamMutation.isPending;

  const copyJoinCode = async () => {
    if (!team.joinCode) return;
    try {
      await navigator.clipboard.writeText(team.joinCode);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      setActionError("Unable to copy code in this browser");
    }
  };

  const handleRename = (e: FormEvent) => {
    e.preventDefault();
    const trimmed = nameInput.trim();
    if (!trimmed || trimmed === team.name) return;
    setActionError(null);
    setConfirmError(null);
    setNameSaved(false);
    setConfirmAction({ kind: "rename", nextName: trimmed });
  };

  const runConfirmedAction = async () => {
    if (!confirmAction) return;
    setActionError(null);
    setConfirmError(null);
    try {
      if (confirmAction.kind === "rename") {
        await updateTeamMutation.mutateAsync({ name: confirmAction.nextName });
        setNameDraft(null);
        setNameSaved(true);
      } else if (confirmAction.kind === "leave") {
        await leaveTeamMutation.mutateAsync();
      } else if (confirmAction.kind === "disband") {
        await disbandTeamMutation.mutateAsync();
      } else if (confirmAction.kind === "rotate") {
        await updateTeamMutation.mutateAsync({ rotateJoinCode: true });
      } else if (confirmAction.kind === "remove") {
        await removeMemberMutation.mutateAsync(confirmAction.member.userId);
      } else if (confirmAction.kind === "transfer") {
        await updateTeamMutation.mutateAsync({
          leaderId: confirmAction.member.userId,
        });
      }
      setConfirmAction(null);
    } catch (err) {
      setConfirmError(
        err instanceof Error ? err.message : "Action could not be completed",
      );
    }
  };

  const renameFieldError = updateTeamMutation.error?.fields.find(
    (f) => f.path === "name",
  )?.message;

  return (
    <div className="space-y-8">
      {(isLocked || hasSubmittedProject) && (
        <div
          className={cn(
            "rounded-sm border bg-card px-4 py-3 text-sm",
            isLocked
              ? "border-warning/60 text-warning"
              : "border-border text-muted-foreground",
          )}
        >
          {isLocked
            ? "Submissions are closed, so your team roster is read-only"
            : "Your project is submitted — disbanding or shrinking below the minimum team size is blocked"}
        </div>
      )}

      <div className="grid divide-y divide-border border-b border-border lg:grid-cols-3 lg:divide-x lg:divide-y-0">
        <section className="space-y-4 pb-6 lg:col-span-2 lg:pr-8">
          <div className="flex flex-wrap items-center justify-between gap-4">
            <div className="space-y-1">
              <p className="font-mono text-xs text-muted-foreground tabular-nums">
                Team name
              </p>
              <h2 className="text-xl font-medium text-foreground">
                {team.name}
              </h2>
            </div>
            <div className="text-right">
              <p
                className={cn(
                  "font-mono text-sm font-medium tabular-nums",
                  team.meetsMinSize ? "text-primary" : "text-warning",
                )}
              >
                {team.memberCount}/{team.maxTeamSize} members
              </p>
              <p className="text-xs text-muted-foreground">
                Minimum {team.minTeamSize} required to submit
              </p>
            </div>
          </div>

          {isLeader && (
            <form
              onSubmit={handleRename}
              className="flex flex-col gap-3 border-t border-border pt-4 sm:flex-row sm:items-end"
            >
              <div className="flex-1 space-y-1.5">
                <Label htmlFor="rename-team-input" className="text-xs text-muted-foreground">
                  Rename team
                </Label>
                <Input
                  id="rename-team-input"
                  maxLength={80}
                  disabled={isLocked || anyBusy}
                  value={nameInput}
                  aria-invalid={Boolean(renameFieldError)}
                  onChange={(e) => {
                    setNameSaved(false);
                    setNameDraft(e.target.value);
                  }}
                />
                {renameFieldError && (
                  <p role="alert" className="text-xs text-destructive">
                    {renameFieldError}
                  </p>
                )}
              </div>
              <div className="flex items-center gap-2">
                <Button
                  type="submit"
                  variant="outline"
                  disabled={
                    isLocked ||
                    anyBusy ||
                    nameInput.trim().length === 0 ||
                    nameInput.trim() === team.name
                  }
                  aria-busy={updateTeamMutation.isPending}
                >
                  {updateTeamMutation.isPending && (
                    <Loader2
                      className="size-4 animate-spin"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
                  <span>Save name</span>
                </Button>
                {nameSaved && (
                  <span className="inline-flex items-center gap-1 text-xs text-primary">
                    <Check className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
                    <span>Saved</span>
                  </span>
                )}
              </div>
            </form>
          )}
        </section>

        <section className="flex flex-col justify-between space-y-4 py-6 lg:py-0 lg:pb-6 lg:pl-8">
          <div className="space-y-2">
            <p className="font-mono text-xs text-muted-foreground tabular-nums">
              Invite code
            </p>
            {isLeader && team.joinCode ? (
              <p className="font-mono text-2xl font-medium text-primary tabular-nums">
                {team.joinCode}
              </p>
            ) : (
              <p className="text-sm text-muted-foreground">
                Only the team leader can view and rotate the invite code
              </p>
            )}
          </div>

          {isLeader && team.joinCode && (
            <div className="flex flex-wrap gap-2 border-t border-border pt-4">
              <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={() => void copyJoinCode()}
              >
                {copied ? (
                  <Check className="size-4 text-primary" strokeWidth={1.5} aria-hidden="true" />
                ) : (
                  <Copy className="size-4" strokeWidth={1.5} aria-hidden="true" />
                )}
                <span>{copied ? "Copied" : "Copy"}</span>
              </Button>
              <Button
                type="button"
                variant="ghost"
                size="sm"
                disabled={isLocked || anyBusy}
                onClick={() => setConfirmAction({ kind: "rotate" })}
              >
                <RefreshCw className="size-4" strokeWidth={1.5} aria-hidden="true" />
                <span>Rotate</span>
              </Button>
            </div>
          )}
        </section>
      </div>

      {actionError && (
        <div
          role="alert"
          className="rounded-sm border border-destructive/60 bg-card px-4 py-3 text-sm text-destructive"
        >
          {actionError}
        </div>
      )}

      <section aria-labelledby="roster-heading" className="space-y-3">
        <div className="flex items-center justify-between">
          <h2 id="roster-heading" className="text-sm font-medium text-foreground">
            Roster
          </h2>
          <span className="font-mono text-xs text-muted-foreground tabular-nums">
            {team.members.length} total
          </span>
        </div>

        <div className="border-t border-border">
          {team.members.map((member) => {
            const safeGithub = safeExternalUrl(member.githubUrl);
            const safeLinkedin = safeExternalUrl(member.linkedinUrl);
            const safeAvatar = safeExternalUrl(member.avatarUrl);
            const isSelf = member.userId === currentUserId;
            const showAvatar =
              Boolean(safeAvatar) && !failedAvatars[member.userId];

            return (
              <div
                key={member.userId}
                className="flex flex-col gap-4 border-b border-border py-4 sm:flex-row sm:items-center sm:justify-between"
              >
                <div className="flex min-w-0 items-center gap-3">
                  {showAvatar && safeAvatar ? (
                    /* eslint-disable-next-line @next/next/no-img-element */
                    <img
                      src={safeAvatar}
                      alt={member.displayName}
                      referrerPolicy="no-referrer"
                      onError={() =>
                        setFailedAvatars((prev) => ({
                          ...prev,
                          [member.userId]: true,
                        }))
                      }
                      className="size-9 shrink-0 rounded-sm border border-border object-cover"
                    />
                  ) : (
                    <div className="flex size-9 shrink-0 items-center justify-center rounded-sm border border-border bg-card font-mono text-xs font-medium text-primary">
                      {getInitials(member.displayName)}
                    </div>
                  )}

                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <p className="truncate text-sm font-medium text-foreground">
                        {member.displayName}
                      </p>
                      {member.isLeader && (
                        <span className="rounded-sm border border-primary/40 bg-secondary px-1.5 py-0.5 font-mono text-[11px] text-primary">
                          Leader
                        </span>
                      )}
                      {isSelf && (
                        <span className="font-mono text-[11px] text-muted-foreground">
                          You
                        </span>
                      )}
                    </div>
                    <p className="truncate text-xs text-muted-foreground">
                      {member.email}
                    </p>
                  </div>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                  {safeGithub && (
                    <a
                      href={safeGithub}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="inline-flex h-8 items-center gap-1 rounded-sm border border-border bg-card px-2.5 text-xs text-muted-foreground transition-colors hover:text-foreground"
                    >
                      <span>GitHub</span>
                      <ExternalLink className="size-3" strokeWidth={1.5} aria-hidden="true" />
                    </a>
                  )}
                  {safeLinkedin && (
                    <a
                      href={safeLinkedin}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="inline-flex h-8 items-center gap-1 rounded-sm border border-border bg-card px-2.5 text-xs text-muted-foreground transition-colors hover:text-foreground"
                    >
                      <span>LinkedIn</span>
                      <ExternalLink className="size-3" strokeWidth={1.5} aria-hidden="true" />
                    </a>
                  )}

                  {isLeader && !isSelf && !isLocked && (
                    <>
                      <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        disabled={anyBusy}
                        onClick={() =>
                          setConfirmAction({ kind: "transfer", member })
                        }
                        className="text-muted-foreground hover:text-foreground"
                      >
                        <UserRoundCheck
                          className="size-4"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                        <span>Make leader</span>
                      </Button>
                      <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        disabled={anyBusy || sizeGuardActive}
                        onClick={() =>
                          setConfirmAction({ kind: "remove", member })
                        }
                        className="text-muted-foreground hover:text-destructive"
                      >
                        <UserMinus
                          className="size-4"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                        <span>Remove</span>
                      </Button>
                    </>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </section>

      <section className="flex flex-wrap items-center justify-between gap-4 border-t border-border pt-6">
        <div className="space-y-1">
          <h2 className="text-sm font-medium text-foreground">
            {isLeader ? "Team actions" : "Leave team"}
          </h2>
          <p className="text-xs text-muted-foreground">
            {isLeader
              ? "Transfer leadership before leaving, or disband the team completely"
              : "Leaving removes you from this team and its draft project"}
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={
              isLocked ||
              anyBusy ||
              sizeGuardActive ||
              (isLeader && (team.memberCount > 1 || hasSubmittedProject))
            }
            onClick={() => {
              setConfirmError(null);
              setConfirmAction({ kind: "leave" });
            }}
          >
            <span>Leave team</span>
          </Button>
          {isLeader && (
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={isLocked || anyBusy || hasSubmittedProject}
              onClick={() => {
                setConfirmError(null);
                setConfirmAction({ kind: "disband" });
              }}
              className="border-destructive/50 text-destructive hover:bg-destructive/10"
            >
              <Trash2 className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Disband team</span>
            </Button>
          )}
        </div>
      </section>

      <Dialog
        open={confirmAction !== null}
        onOpenChange={(open) => {
          if (!open && !anyBusy) {
            setConfirmError(null);
            setConfirmAction(null);
          }
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {confirmAction?.kind === "rename" && "Rename team?"}
              {confirmAction?.kind === "leave" && "Leave team?"}
              {confirmAction?.kind === "disband" && "Disband team?"}
              {confirmAction?.kind === "rotate" && "Rotate invite code?"}
              {confirmAction?.kind === "remove" && "Remove member?"}
              {confirmAction?.kind === "transfer" && "Transfer leadership?"}
            </DialogTitle>
            <DialogDescription>
              {confirmAction?.kind === "rename" &&
                `Update your team name from "${team.name}" to "${confirmAction.nextName}"?`}
              {confirmAction?.kind === "leave" &&
                (team.memberCount === 1
                  ? "You are the last member. Leaving will disband the team and delete its draft project."
                  : "Are you sure you want to leave this team?")}
              {confirmAction?.kind === "disband" &&
                "This permanently removes the team, its memberships, and any unsubmitted project draft."}
              {confirmAction?.kind === "rotate" &&
                "Generating a new invite code immediately invalidates the old code."}
              {confirmAction?.kind === "remove" &&
                `Remove ${confirmAction.member.displayName} from ${team.name}?`}
              {confirmAction?.kind === "transfer" &&
                `Make ${confirmAction.member.displayName} the new team leader? Only the leader can view and rotate the invite code or remove members.`}
            </DialogDescription>
          </DialogHeader>
          {confirmError && (
            <p role="alert" className="text-xs text-destructive">
              {confirmError}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              size="sm"
              disabled={anyBusy}
              onClick={() => setConfirmAction(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant={
                confirmAction?.kind === "disband" ||
                confirmAction?.kind === "remove" ||
                confirmAction?.kind === "leave"
                  ? "destructive"
                  : "default"
              }
              size="sm"
              disabled={anyBusy}
              aria-busy={anyBusy}
              onClick={() => void runConfirmedAction()}
            >
              {anyBusy && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Confirm</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

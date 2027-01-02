"use client";

import { useState, type FormEvent } from "react";
import Link from "next/link";
import { notFound, useRouter } from "next/navigation";
import { ArrowLeft, Loader2, Trash2, UserRoundCheck } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { Button, buttonVariants } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { Textarea } from "@/components/ui/textarea";
import {
  useDisbandAdminTeam,
  useTransferAdminTeamLeader,
} from "@/hooks/mutations/use-admin-team-mutations";
import { useAdminTeam } from "@/hooks/queries/use-admin-teams";
import { getInitials, safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";
import type { TeamMemberDto } from "@/types/api/teams";

export function AdminTeamDetailView({
  teamId,
  basePath = "/admin",
  canManage = true,
  index = "06",
}: {
  teamId: string;
  basePath?: "/admin" | "/oc";
  canManage?: boolean;
  index?: string;
}) {
  const router = useRouter();
  const teamQuery = useAdminTeam(teamId);
  const transferMutation = useTransferAdminTeamLeader(teamId);
  const disbandMutation = useDisbandAdminTeam(teamId);

  const [transferTarget, setTransferTarget] = useState<TeamMemberDto | null>(
    null,
  );
  const [disbandOpen, setDisbandOpen] = useState(false);
  const [reason, setReason] = useState("");

  if (teamQuery.error?.status === 404 || teamQuery.error?.status === 400) {
    notFound();
  }

  const team = teamQuery.data;

  const submitTransfer = async (e: FormEvent) => {
    e.preventDefault();
    if (!transferTarget || !reason.trim()) return;
    try {
      await transferMutation.mutateAsync({
        newLeaderId: transferTarget.userId,
        reason: reason.trim(),
      });
      setTransferTarget(null);
      setReason("");
    } catch {
      // Kept open with inline error
    }
  };

  const submitDisband = async (e: FormEvent) => {
    e.preventDefault();
    if (!reason.trim()) return;
    try {
      await disbandMutation.mutateAsync({ reason: reason.trim() });
      setDisbandOpen(false);
      router.replace(`${basePath}/teams`);
    } catch {
      // Kept open with inline error
    }
  };

  return (
    <div>
      <PageHeader
        index={index}
        title={team?.name ?? "Team detail"}
        description={
          canManage
            ? "Review membership and manage team leadership."
            : "View members and the team invite code."
        }
        actions={
          <Link
            href={`${basePath}/teams`}
            className={buttonVariants({ variant: "outline" })}
          >
            <ArrowLeft
              className="size-4"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <span>Back to teams</span>
          </Link>
        }
      />

      <main className="w-full space-y-8 px-6 py-8 sm:px-8">
        {teamQuery.isPending && (
          <div className="space-y-4" aria-busy="true" aria-label="Loading team">
            <div className="staff-team-stats">
              {[0, 1, 2].map((i) => (
                <div key={i} className="space-y-3">
                  <Skeleton className="h-4 w-24" />
                  <Skeleton className="h-7 w-32" />
                </div>
              ))}
            </div>
            <Skeleton className="h-6 w-36" />
            {[0, 1, 2].map((i) => (
              <div key={i} className="flex gap-3">
                <Skeleton className="size-10" />
                <div className="space-y-2">
                  <Skeleton className="h-4 w-32" />
                  <Skeleton className="h-4 w-44" />
                </div>
              </div>
            ))}
          </div>
        )}

        {!teamQuery.isPending &&
          teamQuery.error &&
          teamQuery.error.status !== 404 &&
          teamQuery.error.status !== 400 && (
            <div
              role="alert"
              className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
            >
              <p className="text-sm text-destructive">
                {teamQuery.error.message}
              </p>
              <Button
                variant="outline"
                disabled={teamQuery.isFetching}
                aria-busy={teamQuery.isFetching}
                onClick={() => void teamQuery.refetch()}
              >
                {teamQuery.isFetching && (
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

        {team && (
          <>
            <section className="staff-team-stats">
              <div className="pb-6 sm:pr-6">
                <p className="text-xs text-muted-foreground">Invite code</p>
                <p className="mt-1 font-mono text-2xl font-medium text-primary tabular-nums">
                  {team.joinCode}
                </p>
              </div>
              <div className="py-6 sm:px-6 sm:py-0 sm:pb-6">
                <p className="text-xs text-muted-foreground">Roster size</p>
                <p className="mt-1 font-mono text-2xl font-medium text-foreground tabular-nums">
                  {team.memberCount}/{team.maxTeamSize}
                </p>
                <p className="mt-1 text-xs text-muted-foreground">
                  Minimum {team.minTeamSize} required
                </p>
              </div>
              <div className="pt-6 sm:pl-6 sm:pt-0 sm:pb-6">
                <p className="text-xs text-muted-foreground">Team size</p>
                <p
                  className={cn(
                    "mt-1 font-mono text-lg font-medium",
                    team.meetsMinSize ? "text-primary" : "text-warning",
                  )}
                >
                  {team.meetsMinSize ? "Meets minimum" : "Below minimum"}
                </p>
              </div>
            </section>

            <section className="space-y-3">
              <h2 className="text-sm font-medium text-foreground">Members</h2>
              <div className="border-t border-border">
                {team.members.map((member) => {
                  const safeAvatar = safeExternalUrl(member.avatarUrl);
                  return (
                    <div
                      key={member.userId}
                      className="flex flex-col gap-3 border-b border-border py-4 sm:flex-row sm:items-center sm:justify-between"
                    >
                      <div className="flex min-w-0 items-center gap-3">
                        {safeAvatar ? (
                          /* eslint-disable-next-line @next/next/no-img-element */
                          <img
                            src={safeAvatar}
                            alt={member.displayName}
                            referrerPolicy="no-referrer"
                            className="size-10 shrink-0 rounded-full border border-border object-cover"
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
                              <span className="font-mono text-[11px] text-primary">
                                Leader
                              </span>
                            )}
                          </div>
                          <p className="text-sm text-muted-foreground">
                            {member.email}
                          </p>
                        </div>
                      </div>

                      {canManage && !member.isLeader && (
                        <Button
                          type="button"
                          variant="outline"
                          size="sm"
                          onClick={() => {
                            transferMutation.reset();
                            setReason("");
                            setTransferTarget(member);
                          }}
                        >
                          <UserRoundCheck
                            className="size-4"
                            strokeWidth={1.5}
                            aria-hidden="true"
                          />
                          <span>Transfer leader</span>
                        </Button>
                      )}
                    </div>
                  );
                })}
              </div>
            </section>

            {canManage && (
              <section className="flex flex-col gap-4 border-t border-destructive/40 pt-6 sm:flex-row sm:items-center sm:justify-between">
                <div className="space-y-1">
                  <h2 className="text-sm font-medium text-destructive">
                    Emergency disband
                  </h2>
                  <p className="text-xs text-muted-foreground">
                    Permanently removes this team, its memberships, and its
                    project regardless of event window
                  </p>
                </div>
                <Button
                  type="button"
                  variant="destructive"
                  onClick={() => {
                    disbandMutation.reset();
                    setReason("");
                    setDisbandOpen(true);
                  }}
                >
                  <Trash2
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                  <span>Disband team</span>
                </Button>
              </section>
            )}
          </>
        )}
      </main>

      {canManage && (
        <>
          <Dialog
            open={transferTarget !== null}
            onOpenChange={(open) => {
              if (!open && !transferMutation.isPending) setTransferTarget(null);
            }}
          >
            <DialogContent className="sm:max-w-md">
              <form onSubmit={submitTransfer} className="space-y-4">
                <DialogHeader>
                  <DialogTitle>Force-transfer leadership?</DialogTitle>
                  <DialogDescription>
                    Make {transferTarget?.displayName} the leader of{" "}
                    {team?.name}.
                  </DialogDescription>
                </DialogHeader>
                <div className="space-y-2">
                  <Label htmlFor="transfer-reason">Reason</Label>
                  <Textarea
                    id="transfer-reason"
                    required
                    rows={2}
                    maxLength={500}
                    value={reason}
                    placeholder="Reason for emergency override"
                    onChange={(e) => setReason(e.target.value)}
                  />
                </div>
                {transferMutation.error && (
                  <p role="alert" className="text-xs text-destructive">
                    {transferMutation.error.message}
                  </p>
                )}
                <DialogFooter>
                  <Button
                    type="button"
                    variant="ghost"
                    disabled={transferMutation.isPending}
                    onClick={() => setTransferTarget(null)}
                  >
                    Cancel
                  </Button>
                  <Button
                    type="submit"
                    disabled={!reason.trim() || transferMutation.isPending}
                    aria-busy={transferMutation.isPending}
                  >
                    {transferMutation.isPending && (
                      <Loader2
                        className="size-4 animate-spin"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                    )}
                    <span>Confirm transfer</span>
                  </Button>
                </DialogFooter>
              </form>
            </DialogContent>
          </Dialog>

          <Dialog
            open={disbandOpen}
            onOpenChange={(open) => {
              if (!open && !disbandMutation.isPending) setDisbandOpen(false);
            }}
          >
            <DialogContent className="sm:max-w-md">
              <form onSubmit={submitDisband} className="space-y-4">
                <DialogHeader>
                  <DialogTitle>Force-disband team?</DialogTitle>
                  <DialogDescription>
                    This permanently deletes {team?.name}, its memberships, and
                    any associated project.
                  </DialogDescription>
                </DialogHeader>
                <div className="space-y-2">
                  <Label htmlFor="disband-reason">Reason</Label>
                  <Textarea
                    id="disband-reason"
                    required
                    rows={2}
                    maxLength={500}
                    value={reason}
                    placeholder="Reason for force-disbanding"
                    onChange={(e) => setReason(e.target.value)}
                  />
                </div>
                {disbandMutation.error && (
                  <p role="alert" className="text-xs text-destructive">
                    {disbandMutation.error.message}
                  </p>
                )}
                <DialogFooter>
                  <Button
                    type="button"
                    variant="ghost"
                    disabled={disbandMutation.isPending}
                    onClick={() => setDisbandOpen(false)}
                  >
                    Cancel
                  </Button>
                  <Button
                    type="submit"
                    variant="destructive"
                    disabled={!reason.trim() || disbandMutation.isPending}
                    aria-busy={disbandMutation.isPending}
                  >
                    {disbandMutation.isPending && (
                      <Loader2
                        className="size-4 animate-spin"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                    )}
                    <span>Disband team</span>
                  </Button>
                </DialogFooter>
              </form>
            </DialogContent>
          </Dialog>
        </>
      )}
    </div>
  );
}

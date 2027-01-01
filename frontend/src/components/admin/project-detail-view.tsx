"use client";

import { useMemo, useState, type FormEvent } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import {
  ArrowLeft,
  Award,
  ExternalLink,
  Loader2,
  RotateCcw,
  ShieldAlert,
  Trash2,
} from "lucide-react";

import { SELECT_CLASS } from "@/components/admin/form-styles";
import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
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
  useAssignProjectAward,
  useDisqualifyAdminProject,
  useReinstateAdminProject,
  useRemoveProjectAward,
} from "@/hooks/mutations/use-admin-project-mutations";
import { useAdminProject } from "@/hooks/queries/use-admin-projects";
import { useTracks } from "@/hooks/queries/use-tracks";
import { safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";
import type { ProjectAwardDto } from "@/types/api/admin";

function ExternalLinkChip({
  href,
  label,
}: {
  href: string | null | undefined;
  label: string;
}) {
  const safe = safeExternalUrl(href);
  if (!safe) return null;
  return (
    <a
      href={safe}
      target="_blank"
      rel="noopener noreferrer"
      className="inline-flex h-8 items-center gap-1.5 rounded-sm border border-border bg-card px-3 text-xs text-foreground transition-colors hover:border-primary/60 hover:text-primary"
    >
      <span>{label}</span>
      <ExternalLink className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
    </a>
  );
}

export function AdminProjectDetailView({
  projectId,
  basePath = "/admin",
  canManage = true,
  index = "07",
}: {
  projectId: string;
  basePath?: "/admin" | "/oc";
  canManage?: boolean;
  index?: string;
}) {
  const projectQuery = useAdminProject(projectId);
  const tracksQuery = useTracks(undefined, canManage);
  const assignAward = useAssignProjectAward(projectId);
  const removeAward = useRemoveProjectAward(projectId);
  const disqualifyMutation = useDisqualifyAdminProject(projectId);
  const reinstateMutation = useReinstateAdminProject(projectId);

  const [selectedPrizeId, setSelectedPrizeId] = useState("");
  const [confirmAssignOpen, setConfirmAssignOpen] = useState(false);
  const [confirmRemoveAward, setConfirmRemoveAward] =
    useState<ProjectAwardDto | null>(null);
  const [modAction, setModAction] = useState<"disqualify" | "reinstate" | null>(
    null,
  );
  const [reason, setReason] = useState("");

  if (projectQuery.error?.status === 404 || projectQuery.error?.status === 400) {
    notFound();
  }

  const project = projectQuery.data;

  const availablePrizes = useMemo(() => {
    const awardedIds = new Set(project?.awards.map((a) => a.prizeId) ?? []);
    const options: { id: string; label: string }[] = [];
    for (const track of tracksQuery.data?.items ?? []) {
      for (const prize of track.prizes) {
        if (!awardedIds.has(prize.id)) {
          options.push({
            id: prize.id,
            label: `${track.name} — ${prize.prizeName} (${prize.prize})`,
          });
        }
      }
    }
    return options;
  }, [project?.awards, tracksQuery.data]);

  const selectedPrizeLabel = useMemo(
    () =>
      availablePrizes.find((p) => p.id === selectedPrizeId)?.label ??
      "selected prize",
    [availablePrizes, selectedPrizeId],
  );

  const handleAssignAward = (e: FormEvent) => {
    e.preventDefault();
    if (!selectedPrizeId) return;
    assignAward.reset();
    setConfirmAssignOpen(true);
  };

  const confirmAssignAward = async () => {
    if (!selectedPrizeId) return;
    try {
      await assignAward.mutateAsync({ prizeId: selectedPrizeId });
      setSelectedPrizeId("");
      setConfirmAssignOpen(false);
    } catch {
      // Kept open with inline error
    }
  };

  const handleRemoveAward = async () => {
    if (!confirmRemoveAward) return;
    try {
      await removeAward.mutateAsync(confirmRemoveAward.prizeId);
      setConfirmRemoveAward(null);
    } catch {
      // Kept open with inline error
    }
  };

  const handleModeration = async (e: FormEvent) => {
    e.preventDefault();
    if (!modAction || !reason.trim()) return;
    try {
      if (modAction === "disqualify") {
        await disqualifyMutation.mutateAsync({ reason: reason.trim() });
      } else {
        await reinstateMutation.mutateAsync({ reason: reason.trim() });
      }
      setModAction(null);
      setReason("");
    } catch {
      // Kept open with inline error
    }
  };

  const modBusy = disqualifyMutation.isPending || reinstateMutation.isPending;
  const modError = disqualifyMutation.error ?? reinstateMutation.error;
  const safeLogo = safeExternalUrl(project?.logoUrl);
  const safeCover = safeExternalUrl(project?.coverImageUrl);

  return (
    <div>
      <PageHeader
        index={index}
        title={project?.name?.trim() || "Project detail"}
        description={
          project ? `Team: ${project.teamName}` : "Inspect submission details"
        }
        actions={
          <Link
            href={`${basePath}/projects`}
            className="inline-flex h-9 items-center gap-1.5 rounded-sm border border-border bg-card px-3 text-xs font-medium text-foreground transition-colors hover:border-foreground/40"
          >
            <ArrowLeft className="size-4" strokeWidth={1.5} aria-hidden="true" />
            <span>Back to projects</span>
          </Link>
        }
      />

      <main className="w-full space-y-10 px-6 py-8 sm:px-8">
        {projectQuery.isPending && (
          <div className="space-y-6" aria-busy="true" aria-label="Loading project">
            <Skeleton className="h-24 w-full rounded-sm bg-card" />
            <Skeleton className="h-56 w-full rounded-sm bg-card" />
          </div>
        )}

        {!projectQuery.isPending &&
          projectQuery.error &&
          projectQuery.error.status !== 404 &&
          projectQuery.error.status !== 400 && (
            <div
              role="alert"
              className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
            >
              <p className="text-sm text-destructive">
                {projectQuery.error.message}
              </p>
              <Button
                variant="outline"
                disabled={projectQuery.isFetching}
                aria-busy={projectQuery.isFetching}
                onClick={() => void projectQuery.refetch()}
              >
                {projectQuery.isFetching && (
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

        {project && (
          <>
            <section className="flex flex-col gap-6 border-b border-border pb-8 lg:flex-row lg:items-start lg:justify-between">
              <div className="flex min-w-0 items-start gap-4">
                {safeLogo && (
                  /* eslint-disable-next-line @next/next/no-img-element */
                  <img
                    src={safeLogo}
                    alt={project.name ?? "Project logo"}
                    referrerPolicy="no-referrer"
                    className="size-16 shrink-0 rounded-sm border border-border object-cover"
                  />
                )}
                <div className="min-w-0 space-y-2">
                  <div className="flex flex-wrap items-center gap-3">
                    <span
                      className={cn(
                        "font-mono text-xs font-medium",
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
                          ? "Disqualified"
                          : "Draft"}
                    </span>
                    {project.mainTrack && (
                      <span className="font-mono text-xs text-muted-foreground">
                        {project.mainTrack.name}
                      </span>
                    )}
                  </div>
                  {project.tagline && (
                    <p className="text-sm text-foreground">{project.tagline}</p>
                  )}
                  <div className="flex flex-wrap gap-2 pt-1">
                    <ExternalLinkChip
                      href={project.sourceCodeUrl}
                      label="Source code"
                    />
                    <ExternalLinkChip
                      href={project.liveDemoUrl}
                      label="Live demo"
                    />
                    <ExternalLinkChip
                      href={project.pitchDeckUrl}
                      label="Pitch deck"
                    />
                    <ExternalLinkChip
                      href={project.demoVideoUrl}
                      label="Demo video"
                    />
                  </div>
                </div>
              </div>

              {canManage && (
                <div className="flex shrink-0 flex-wrap gap-2">
                  {project.status !== "DISQUALIFIED" && (
                    <Button
                      type="button"
                      variant="destructive"
                      onClick={() => {
                        disqualifyMutation.reset();
                        setReason("");
                        setModAction("disqualify");
                      }}
                    >
                      <ShieldAlert
                        className="size-4"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                      <span>Disqualify</span>
                    </Button>
                  )}
                  {project.status === "DISQUALIFIED" && (
                    <Button
                      type="button"
                      variant="outline"
                      onClick={() => {
                        reinstateMutation.reset();
                        setReason("");
                        setModAction("reinstate");
                      }}
                    >
                      <RotateCcw
                        className="size-4"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                      <span>Reinstate</span>
                    </Button>
                  )}
                </div>
              )}
            </section>

            {project.disqualificationReason && (
              <div className="border-b border-destructive/50 pb-6 text-sm">
                <p className="font-medium text-destructive">
                  Disqualification reason
                </p>
                <p className="mt-1 text-muted-foreground">
                  {project.disqualificationReason}
                </p>
              </div>
            )}

            <section className="space-y-4 border-b border-border pb-8">
              <h2 className="text-sm font-medium text-foreground">Awards</h2>

              {project.awards.length > 0 ? (
                <div className="border-t border-border">
                  {project.awards.map((award) => (
                    <div
                      key={award.awardId}
                      className="flex flex-wrap items-center justify-between gap-3 border-b border-border py-3 text-sm"
                    >
                      <div className="flex flex-wrap items-center gap-2.5">
                        <Award
                          className="size-4 text-primary"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                        <span className="font-medium text-foreground">
                          {award.prizeName}
                        </span>
                        <span className="font-mono text-xs text-primary">
                          {award.prize}
                        </span>
                        <span className="text-xs text-muted-foreground">
                          {award.trackName}
                        </span>
                      </div>
                      {canManage && (
                        <Button
                          type="button"
                          variant="ghost"
                          size="sm"
                          onClick={() => {
                            removeAward.reset();
                            setConfirmRemoveAward(award);
                          }}
                          className="text-muted-foreground hover:text-destructive"
                        >
                          <Trash2
                            className="size-4"
                            strokeWidth={1.5}
                            aria-hidden="true"
                          />
                          <span>Remove</span>
                        </Button>
                      )}
                    </div>
                  ))}
                </div>
              ) : (
                <p className="text-xs text-muted-foreground">
                  No awards assigned yet
                </p>
              )}

              {canManage && project.status === "SUBMITTED" && (
                <form
                  onSubmit={handleAssignAward}
                  className="flex flex-wrap items-end gap-3 pt-2"
                >
                  <div className="min-w-64 flex-1 space-y-1.5">
                    <Label
                      htmlFor="assign-prize-select"
                      className="text-xs text-muted-foreground"
                    >
                      Assign a prize
                    </Label>
                    <select
                      id="assign-prize-select"
                      value={selectedPrizeId}
                      onChange={(e) => setSelectedPrizeId(e.target.value)}
                      className={cn(SELECT_CLASS, "w-full")}
                    >
                      <option value="">Select prize tier</option>
                      {availablePrizes.map((p) => (
                        <option key={p.id} value={p.id}>
                          {p.label}
                        </option>
                      ))}
                    </select>
                  </div>
                  <Button
                    type="submit"
                    disabled={!selectedPrizeId || assignAward.isPending}
                    aria-busy={assignAward.isPending}
                  >
                    {assignAward.isPending && (
                      <Loader2
                        className="size-4 animate-spin"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                    )}
                    <span>Assign award</span>
                  </Button>
                </form>
              )}

              {assignAward.error && !confirmAssignOpen && (
                <p role="alert" className="text-xs text-destructive">
                  {assignAward.error.message}
                </p>
              )}
            </section>

            <section className="grid gap-8 border-b border-border pb-8 lg:grid-cols-2">
              <div className="space-y-2">
                <h2 className="text-sm font-medium text-foreground">
                  Description
                </h2>
                <p className="whitespace-pre-wrap text-sm leading-relaxed text-muted-foreground">
                  {project.description?.trim() || "Not provided"}
                </p>
              </div>
              <div className="space-y-2">
                <h2 className="text-sm font-medium text-foreground">
                  How it was built
                </h2>
                <p className="whitespace-pre-wrap text-sm leading-relaxed text-muted-foreground">
                  {project.howItsMade?.trim() || "Not provided"}
                </p>
              </div>
            </section>

            {(safeCover || project.galleryImages.length > 0) && (
              <section className="space-y-4 border-b border-border pb-8">
                <h2 className="text-sm font-medium text-foreground">Media</h2>
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                  {safeCover && (
                    <figure className="space-y-1.5">
                      {/* eslint-disable-next-line @next/next/no-img-element */}
                      <img
                        src={safeCover}
                        alt="Cover"
                        referrerPolicy="no-referrer"
                        className="aspect-video w-full rounded-sm border border-border object-cover"
                      />
                      <figcaption className="text-xs text-muted-foreground">
                        Cover image
                      </figcaption>
                    </figure>
                  )}
                  {project.galleryImages.map((img, idx) => {
                    const safeUrl = safeExternalUrl(img.url);
                    if (!safeUrl) return null;
                    return (
                      <figure key={idx} className="space-y-1.5">
                        {/* eslint-disable-next-line @next/next/no-img-element */}
                        <img
                          src={safeUrl}
                          alt={img.caption ?? `Screenshot ${idx + 1}`}
                          referrerPolicy="no-referrer"
                          className="aspect-video w-full rounded-sm border border-border object-cover"
                        />
                        {img.caption && (
                          <figcaption className="text-xs text-muted-foreground">
                            {img.caption}
                          </figcaption>
                        )}
                      </figure>
                    );
                  })}
                </div>
              </section>
            )}

            <section className="grid gap-8 border-b border-border pb-8 lg:grid-cols-2">
              <div className="space-y-3">
                <h2 className="text-sm font-medium text-foreground">
                  Chains & deployments
                </h2>
                {project.chains.length > 0 && (
                  <p className="font-mono text-xs text-foreground">
                    {project.chains.join(" · ")}
                  </p>
                )}
                {project.deployments.length > 0 ? (
                  <div className="border-t border-border">
                    {project.deployments.map((dep, idx) => {
                      const safeExplorer = safeExternalUrl(dep.explorerUrl);
                      return (
                        <div
                          key={idx}
                          className="flex flex-col gap-1 border-b border-border py-2.5 text-xs"
                        >
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <span className="font-medium text-foreground">
                              {dep.contractName}
                            </span>
                            <span className="font-mono text-muted-foreground">
                              {dep.chain} · {dep.network}
                            </span>
                          </div>
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <span className="break-all font-mono text-muted-foreground">
                              {dep.contractAddress}
                            </span>
                            {safeExplorer && (
                              <a
                                href={safeExplorer}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="text-primary hover:underline"
                              >
                                Explorer
                              </a>
                            )}
                          </div>
                        </div>
                      );
                    })}
                  </div>
                ) : (
                  <p className="text-xs text-muted-foreground">
                    No contract deployments listed
                  </p>
                )}
              </div>

              <div className="space-y-3">
                <h2 className="text-sm font-medium text-foreground">
                  Team members
                </h2>
                <div className="border-t border-border">
                  {project.members.map((m) => (
                    <div
                      key={m.userId}
                      className="flex flex-wrap items-center justify-between gap-2 border-b border-border py-2.5 text-xs"
                    >
                      <span className="font-medium text-foreground">
                        {m.displayName}
                        {m.isLeader && (
                          <span className="ml-2 font-mono text-primary">
                            Leader
                          </span>
                        )}
                      </span>
                      <span className="font-mono text-muted-foreground">
                        {m.email}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            </section>

            <section className="space-y-4">
              <h2 className="text-sm font-medium text-foreground">
                Sponsor track applications
              </h2>
              {project.sponsorApplications.length === 0 ? (
                <p className="text-xs text-muted-foreground">
                  No sponsor track applications attached
                </p>
              ) : (
                <div className="divide-y divide-border border-y border-border">
                  {project.sponsorApplications.map((app) => (
                    <div key={app.id} className="space-y-3 py-5">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex flex-wrap items-center gap-2.5">
                          <h3 className="text-sm font-medium text-foreground">
                            {app.trackName}
                          </h3>
                          {app.sponsorName && (
                            <span className="font-mono text-xs text-muted-foreground">
                              {app.sponsorName}
                            </span>
                          )}
                        </div>
                        {app.feedbackRating !== null && (
                          <span className="font-mono text-xs text-primary tabular-nums">
                            Rating {app.feedbackRating}/10
                          </span>
                        )}
                      </div>
                      {app.integrationExplanation && (
                        <p className="whitespace-pre-wrap text-sm text-muted-foreground">
                          {app.integrationExplanation}
                        </p>
                      )}
                      {app.feedbackComment && (
                        <p className="text-xs text-muted-foreground">
                          Feedback: {app.feedbackComment}
                        </p>
                      )}
                      {app.codeReferenceUrls.length > 0 && (
                        <div className="flex flex-wrap gap-2">
                          {app.codeReferenceUrls.map((url, idx) => (
                            <ExternalLinkChip
                              key={idx}
                              href={url}
                              label={`Code reference ${idx + 1}`}
                            />
                          ))}
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </section>
          </>
        )}
      </main>

      {canManage && (
        <>
          <Dialog
            open={confirmAssignOpen}
        onOpenChange={(open) => {
          if (!open && !assignAward.isPending) setConfirmAssignOpen(false);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Assign award?</DialogTitle>
            <DialogDescription>
              Award &ldquo;{selectedPrizeLabel}&rdquo; to{" "}
              {project?.name?.trim() || "this project"}?
            </DialogDescription>
          </DialogHeader>
          {assignAward.error && (
            <p role="alert" className="text-xs text-destructive">
              {assignAward.error.message}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={assignAward.isPending}
              onClick={() => setConfirmAssignOpen(false)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              disabled={assignAward.isPending}
              aria-busy={assignAward.isPending}
              onClick={() => void confirmAssignAward()}
            >
              {assignAward.isPending && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Assign award</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog
        open={confirmRemoveAward !== null}
        onOpenChange={(open) => {
          if (!open && !removeAward.isPending) setConfirmRemoveAward(null);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Remove award?</DialogTitle>
            <DialogDescription>
              Remove &ldquo;{confirmRemoveAward?.prizeName}&rdquo; from this project?
            </DialogDescription>
          </DialogHeader>
          {removeAward.error && (
            <p role="alert" className="text-xs text-destructive">
              {removeAward.error.message}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={removeAward.isPending}
              onClick={() => setConfirmRemoveAward(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              disabled={removeAward.isPending}
              aria-busy={removeAward.isPending}
              onClick={() => void handleRemoveAward()}
            >
              {removeAward.isPending && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Remove</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog
        open={modAction !== null}
        onOpenChange={(open) => {
          if (!open && !modBusy) setModAction(null);
        }}
      >
        <DialogContent className="sm:max-w-md">
          <form onSubmit={handleModeration} className="space-y-4">
            <DialogHeader>
              <DialogTitle>
                {modAction === "disqualify"
                  ? "Disqualify project?"
                  : "Reinstate project?"}
              </DialogTitle>
              <DialogDescription>
                {modAction === "disqualify"
                  ? "This removes the project from judging and public showcase."
                  : project?.submittedAt
                    ? "This restores the project back to submitted status."
                    : "This restores the project back to draft status."}
              </DialogDescription>
            </DialogHeader>
            <div className="space-y-2">
              <Label htmlFor="mod-reason">Reason</Label>
              <Textarea
                id="mod-reason"
                required
                rows={2}
                maxLength={500}
                value={reason}
                placeholder="Reason recorded for this moderation decision"
                onChange={(e) => setReason(e.target.value)}
              />
            </div>
            {modError && (
              <p role="alert" className="text-xs text-destructive">
                {modError.message}
              </p>
            )}
            <DialogFooter>
              <Button
                type="button"
                variant="ghost"
                disabled={modBusy}
                onClick={() => setModAction(null)}
              >
                Cancel
              </Button>
              <Button
                type="submit"
                variant={modAction === "disqualify" ? "destructive" : "default"}
                disabled={!reason.trim() || modBusy}
                aria-busy={modBusy}
              >
                {modBusy && (
                  <Loader2
                    className="size-4 animate-spin"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                )}
                <span>Confirm</span>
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

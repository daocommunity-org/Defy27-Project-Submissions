"use client";

import { type ComponentProps, useState } from "react";
import { AlertCircle, Check, Loader2, Send } from "lucide-react";

import { SubmissionCelebration } from "@/components/projects/submission-celebration";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  describeMissingField,
  type ProjectStepId,
} from "@/lib/projects/completion-labels";
import { cn } from "@/lib/utils";
import type { ProjectDetailDto } from "@/types/api/projects";
import type { TeamDetailDto } from "@/types/api/teams";

type Celebration = ComponentProps<typeof SubmissionCelebration>;

interface ReviewSubmitStepProps {
  project: ProjectDetailDto;
  team: TeamDetailDto;
  submissionsOpen: boolean;
  isDirty: boolean;
  isSaving: boolean;
  isSubmitting: boolean;
  submitError: string | null;
  hasConflict?: boolean;
  reloadError?: string | null;
  onReloadLatest?: () => Promise<boolean>;
  onJumpToStep: (step: ProjectStepId) => void;
  onSaveDraft: () => Promise<boolean>;
  onConfirmSubmit: () => Promise<Celebration | null>;
}

export function ReviewSubmitStep({
  project,
  team,
  submissionsOpen,
  isDirty,
  isSaving,
  isSubmitting,
  submitError,
  hasConflict = false,
  reloadError = null,
  onReloadLatest,
  onJumpToStep,
  onSaveDraft,
  onConfirmSubmit,
}: ReviewSubmitStepProps) {
  const [confirmOpen, setConfirmOpen] = useState(false);

  const [celebration, setCelebration] = useState<Celebration | null>(null);
  const missing = project.completion.missingFields;
  const eligible = project.status !== "DISQUALIFIED";
  const submitLabel =
    project.status === "SUBMITTED" ? "Resubmit project" : "Submit project";
  const validTeamSize =
    team.meetsMinSize && team.memberCount <= team.maxTeamSize;
  const canSubmit =
    eligible &&
    submissionsOpen &&
    validTeamSize &&
    project.completion.readyToSubmit &&
    !isDirty;

  return (
    <div className="space-y-8">
      <div className="space-y-1">
        <h2 className="text-lg font-medium text-foreground">
          Review and submit
        </h2>
        <p className="text-sm text-muted-foreground">
          Check your team size and required fields before submitting
        </p>
      </div>

      <section className="space-y-3 border-t border-border pt-6">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-medium text-foreground">Team check</h3>
          <span
            className={cn(
              "font-mono text-xs tabular-nums",
              validTeamSize ? "text-primary" : "text-warning",
            )}
          >
            {team.memberCount}/{team.maxTeamSize} members
          </span>
        </div>
        {validTeamSize ? (
          <div className="flex items-center gap-2 text-sm text-primary">
            <Check className="size-4" strokeWidth={1.5} aria-hidden="true" />
            <span>
              Team size meets the requirement ({team.minTeamSize}–
              {team.maxTeamSize})
            </span>
          </div>
        ) : (
          <div className="flex items-center gap-2 text-sm text-warning">
            <AlertCircle
              className="size-4"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <span>
              Your team needs {team.minTeamSize}–{team.maxTeamSize} members to
              submit
            </span>
          </div>
        )}
      </section>

      <section className="space-y-3 pt-2">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-medium text-foreground">
            Required fields
          </h3>
          <span
            className={cn(
              "rounded-full px-2.5 py-0.5 font-mono text-xs tabular-nums",
              missing.length === 0
                ? "bg-primary/15 text-primary"
                : "bg-warning/15 text-warning",
            )}
          >
            {missing.length === 0
              ? "All complete"
              : `${missing.length} missing`}
          </span>
        </div>

        {missing.length === 0 ? (
          <div className="flex items-center gap-2 rounded-xl bg-primary/10 px-4 py-3.5 text-sm text-primary">
            <Check className="size-4" strokeWidth={1.5} aria-hidden="true" />
            <span>
              Every required project and sponsor track field is complete
            </span>
          </div>
        ) : (
          <div className="space-y-2">
            {missing.map((field) => {
              const info = describeMissingField(field);
              return (
                <button
                  key={field}
                  type="button"
                  onClick={() => onJumpToStep(info.step)}
                  className="group flex w-full items-center justify-between gap-4 rounded-xl bg-background/40 px-4 py-3 text-left text-sm transition-colors hover:bg-background/70"
                >
                  <span className="flex items-center gap-2.5 text-foreground">
                    <span
                      className="size-1.5 shrink-0 rounded-full bg-warning"
                      aria-hidden="true"
                    />
                    {info.label}
                  </span>
                  <span className="shrink-0 rounded-full bg-foreground/5 px-3 py-1 text-xs font-medium text-muted-foreground transition-colors group-hover:bg-primary/15 group-hover:text-primary">
                    Fix
                  </span>
                </button>
              );
            })}
          </div>
        )}
      </section>

      {isDirty && eligible && submissionsOpen && (
        <div className="flex flex-col gap-3 rounded-xl border border-warning/60 bg-card p-4 sm:flex-row sm:items-center sm:justify-between">
          <p className="text-sm text-warning">
            Save your latest edits before submitting so the checklist reflects
            them
          </p>
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={isSaving || !submissionsOpen}
            aria-busy={isSaving}
            onClick={() => void onSaveDraft()}
          >
            {isSaving && (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Save draft</span>
          </Button>
        </div>
      )}

      {submitError && (
        <div
          role="alert"
          className="rounded-xl border border-destructive/60 bg-card px-4 py-3 text-sm text-destructive"
        >
          {submitError}
        </div>
      )}

      {eligible && submissionsOpen ? (
        <div className="flex flex-col gap-3 border-t border-border pt-6 sm:flex-row sm:items-center sm:justify-between">
          <p className="text-xs text-muted-foreground">
            You can edit and resubmit until the deadline
          </p>
          <Button
            type="button"
            disabled={!canSubmit || isSubmitting || isSaving}
            aria-busy={isSubmitting}
            onClick={() => setConfirmOpen(true)}
            className="shadow-[3px_3px_0_0_var(--accent)] active:translate-x-[1px] active:translate-y-[1px]"
          >
            {isSubmitting ? (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            ) : (
              <Send className="size-4" strokeWidth={1.5} aria-hidden="true" />
            )}
            <span>{submitLabel}</span>
          </Button>
        </div>
      ) : (
        <div className="rounded-xl border border-border bg-card p-4 text-sm text-foreground">
          {eligible
            ? "Submissions are closed."
            : "This project is no longer eligible for judging."}
        </div>
      )}

      <Dialog
        open={confirmOpen}
        onOpenChangeComplete={(open) => {
          if (!open) setCelebration(null);
        }}
        onOpenChange={(open) => {
          if (!open && !isSubmitting) setConfirmOpen(false);
        }}
      >
        <DialogContent className="z-[61] max-h-[90dvh] gap-5 overflow-y-auto rounded-2xl bg-card shadow-none backdrop-blur-none">
          {celebration ? (
            <SubmissionCelebration {...celebration} />
          ) : (
            <>
              <DialogHeader>
                <DialogTitle className="pr-6 text-lg leading-snug wrap-anywhere">
                  {project.status === "SUBMITTED" ? "Resubmit" : "Submit"}{" "}
                  {project.name}?
                </DialogTitle>
                <DialogDescription>
                  Judges will see your latest saved version. You can still make
                  changes until submissions close.
                  {project.status === "DRAFT" && (
                    <>
                      {" "}
                      After you submit, your team must stay together with at
                      least {team.minTeamSize} members.
                    </>
                  )}
                </DialogDescription>
              </DialogHeader>
              {submitError && (
                <p role="alert" className="text-xs text-destructive">
                  {submitError}
                </p>
              )}
              {hasConflict && (
                <div className="space-y-2 rounded-xl border border-warning/60 bg-background p-3 text-xs text-warning">
                  <p>
                    A teammate saved a newer version of this project. Reload to
                    get their latest changes before submitting.
                  </p>
                  {reloadError && (
                    <p className="text-destructive">{reloadError}</p>
                  )}
                </div>
              )}
              <DialogFooter>
                {hasConflict && onReloadLatest ? (
                  <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={async () => {
                      const ok = await onReloadLatest();
                      if (ok) setConfirmOpen(false);
                    }}
                  >
                    Reload latest
                  </Button>
                ) : null}
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  disabled={isSubmitting}
                  onClick={() => setConfirmOpen(false)}
                >
                  Cancel
                </Button>
                <Button
                  type="button"
                  size="sm"
                  disabled={!canSubmit || isSaving || isSubmitting || hasConflict}
                  aria-busy={isSubmitting}
                  onClick={async () => {
                    const result = await onConfirmSubmit();
                    if (result) setCelebration(result);
                  }}
                >
                  {isSubmitting && (
                    <Loader2
                      className="size-4 animate-spin"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
                  <span>Confirm submit</span>
                </Button>
              </DialogFooter>
            </>
          )}
        </DialogContent>
      </Dialog>
    </div>
  );
}

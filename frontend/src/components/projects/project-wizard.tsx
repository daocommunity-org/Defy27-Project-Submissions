"use client";

import { useState } from "react";
import { useSearchParams } from "next/navigation";
import {
  AlertTriangle,
  ArrowLeft,
  ArrowRight,
  Check,
  Loader2,
  RefreshCw,
  Save,
} from "lucide-react";

import {
  draftToUpdatePayload,
  projectToDraft,
  type ProjectDraftState,
} from "@/components/projects/draft-state";
import { BasicsStep } from "@/components/projects/steps/basics-step";
import { MediaStep } from "@/components/projects/steps/media-step";
import { ReviewSubmitStep } from "@/components/projects/steps/review-submit-step";
import { SponsorTracksStep } from "@/components/projects/steps/sponsor-tracks-step";
import { TechContractsStep } from "@/components/projects/steps/tech-contracts-step";
import { TrackLinksStep } from "@/components/projects/steps/track-links-step";
import { Button } from "@/components/ui/button";
import {
  useSubmitMyProject,
  useUpdateMyProject,
} from "@/hooks/mutations/use-project-mutations";
import {
  describeMissingField,
  type ProjectStepId,
} from "@/lib/projects/completion-labels";
import { cn } from "@/lib/utils";
import type { ProjectDetailDto } from "@/types/api/projects";
import type { TeamDetailDto } from "@/types/api/teams";
import type { TrackDto } from "@/types/api/tracks";

interface ProjectWizardProps {
  project: ProjectDetailDto;
  team: TeamDetailDto;
  tracks: TrackDto[];
  submissionsOpen: boolean;
  onReloadLatest: () => Promise<void>;
}

const STEPS: { id: ProjectStepId; index: string; label: string }[] = [
  { id: "basics", index: "01", label: "Basics" },
  { id: "track", index: "02", label: "Track & links" },
  { id: "media", index: "03", label: "Media & video" },
  { id: "tech", index: "04", label: "Tech & contracts" },
  { id: "sponsors", index: "05", label: "Sponsor tracks" },
  { id: "review", index: "06", label: "Review & submit" },
];

function isStepId(value: string | null): value is ProjectStepId {
  return STEPS.some((s) => s.id === value);
}

export function ProjectWizard({
  project,
  team,
  tracks,
  submissionsOpen,
  onReloadLatest,
}: ProjectWizardProps) {
  const searchParams = useSearchParams();
  const initialParam = searchParams.get("step");
  const [activeStep, setActiveStep] = useState<ProjectStepId>(
    isStepId(initialParam) ? initialParam : "basics",
  );
  const [draftOverride, setDraftOverride] = useState<ProjectDraftState | null>(
    null,
  );
  const [revisionOverride, setRevisionOverride] = useState<number | null>(null);
  const [savedNotice, setSavedNotice] = useState(false);
  const [hasConflict, setHasConflict] = useState(false);

  const updateMutation = useUpdateMyProject();
  const submitMutation = useSubmitMyProject();

  const isDirty = draftOverride !== null;
  const draft = draftOverride ?? projectToDraft(project);
  const expectedRevision = revisionOverride ?? project.revision;

  const readOnly = project.status !== "DRAFT" || !submissionsOpen;
  const mainTracks = tracks.filter((t) => t.kind === "MAIN");
  const sponsorTracks = tracks.filter((t) => t.kind === "SPONSOR");

  const updateDraft = (patch: Partial<ProjectDraftState>) => {
    setSavedNotice(false);
    setDraftOverride((prev) => ({
      ...(prev ?? projectToDraft(project)),
      ...patch,
    }));
    setRevisionOverride((prev) => prev ?? project.revision);
  };

  const fieldError = (path: string) =>
    updateMutation.error?.fields.find((f) => f.path === path)?.message ??
    submitMutation.error?.fields.find((f) => f.path === path)?.message;

  const missingByStep = new Set<ProjectStepId>(
    project.completion.missingFields.map((f) => describeMissingField(f).step),
  );

  const handleSaveDraft = async (): Promise<boolean> => {
    if (readOnly) return true;
    setSavedNotice(false);
    setHasConflict(false);
    try {
      await updateMutation.mutateAsync(
        draftToUpdatePayload(draft, expectedRevision),
      );
      setDraftOverride(null);
      setRevisionOverride(null);
      setSavedNotice(true);
      return true;
    } catch (err) {
      if (
        typeof err === "object" &&
        err !== null &&
        "status" in err &&
        err.status === 409
      ) {
        setHasConflict(true);
      }
      return false;
    }
  };

  const handleReloadAfterConflict = async () => {
    await onReloadLatest();
    setHasConflict(false);
    setDraftOverride(null);
    setRevisionOverride(null);
    setSavedNotice(false);
    updateMutation.reset();
    submitMutation.reset();
  };

  const handleConfirmSubmit = async () => {
    setHasConflict(false);
    try {
      await submitMutation.mutateAsync({
        expectedRevision,
      });
      setDraftOverride(null);
      setRevisionOverride(null);
    } catch (err) {
      if (
        typeof err === "object" &&
        err !== null &&
        "status" in err &&
        err.status === 409
      ) {
        setHasConflict(true);
      }
    }
  };

  const currentIdx = STEPS.findIndex((s) => s.id === activeStep);
  const prevStep = currentIdx > 0 ? STEPS[currentIdx - 1] : null;
  const nextStep = currentIdx < STEPS.length - 1 ? STEPS[currentIdx + 1] : null;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4 rounded-sm border border-border bg-card px-4 py-3">
        <div className="flex flex-wrap items-center gap-3 text-xs">
          <span
            className={cn(
              "font-mono font-medium",
              project.status === "SUBMITTED"
                ? "text-primary"
                : project.status === "DISQUALIFIED"
                  ? "text-destructive"
                  : "text-foreground",
            )}
          >
            {project.status === "SUBMITTED"
              ? "Submitted"
              : project.status === "DISQUALIFIED"
                ? "Removed"
                : "Draft"}
          </span>
          <span className="text-border">|</span>
          <span className="font-mono text-muted-foreground tabular-nums">
            Rev {expectedRevision}
          </span>
          {!readOnly && isDirty && (
            <>
              <span className="text-border">|</span>
              <span className="text-warning">Unsaved changes</span>
            </>
          )}
          {!readOnly && !isDirty && savedNotice && (
            <>
              <span className="text-border">|</span>
              <span className="inline-flex items-center gap-1 text-primary">
                <Check className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
                <span>Saved</span>
              </span>
            </>
          )}
        </div>

        {!readOnly && (
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={updateMutation.isPending || submitMutation.isPending || !isDirty}
            aria-busy={updateMutation.isPending}
            onClick={() => void handleSaveDraft()}
          >
            {updateMutation.isPending ? (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            ) : (
              <Save className="size-4" strokeWidth={1.5} aria-hidden="true" />
            )}
            <span>Save draft</span>
          </Button>
        )}
      </div>

      {readOnly && (
        <div className="rounded-sm border border-border bg-card px-4 py-3 text-sm text-muted-foreground">
          {project.status === "SUBMITTED"
            ? "Your submission is locked and cannot be edited"
            : project.status === "DISQUALIFIED"
              ? "This project is read-only"
              : "Submissions are currently closed, so your draft is read-only"}
        </div>
      )}

      {hasConflict && (
        <div
          role="alert"
          className="flex flex-col gap-3 rounded-sm border border-warning/60 bg-card p-4 sm:flex-row sm:items-center sm:justify-between"
        >
          <div className="flex items-start gap-2.5 text-sm text-warning">
            <AlertTriangle
              className="mt-0.5 size-4 shrink-0"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <span>
              A teammate saved a newer version of this project. Reload to get their latest changes before saving again.
            </span>
          </div>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() => void handleReloadAfterConflict()}
          >
            <RefreshCw className="size-4" strokeWidth={1.5} aria-hidden="true" />
            <span>Reload latest</span>
          </Button>
        </div>
      )}

      {updateMutation.error && !hasConflict && (
        <div
          role="alert"
          className="rounded-sm border border-destructive/60 bg-card px-4 py-3 text-sm text-destructive"
        >
          {updateMutation.error.message}
        </div>
      )}

      <div className="grid gap-8 lg:grid-cols-[220px_minmax(0,1fr)]">
        <nav aria-label="Submission steps" className="space-y-1">
          {STEPS.map((step) => {
            const active = activeStep === step.id;
            const hasMissing =
              project.status === "DRAFT" &&
              step.id !== "review" &&
              missingByStep.has(step.id);

            return (
              <button
                key={step.id}
                type="button"
                aria-current={active ? "step" : undefined}
                onClick={() => setActiveStep(step.id)}
                className={cn(
                  "flex h-10 w-full items-center justify-between rounded-sm border px-3 text-left text-sm transition-colors",
                  active
                    ? "border-border bg-card font-medium text-foreground"
                    : "border-transparent text-muted-foreground hover:bg-card/60 hover:text-foreground",
                )}
              >
                <span className="flex items-center gap-2.5 truncate">
                  <span className="font-mono text-[11px] text-muted-foreground tabular-nums">
                    {step.index}
                  </span>
                  <span className="truncate">{step.label}</span>
                </span>
                {hasMissing && (
                  <span
                    className="size-1.5 shrink-0 bg-warning"
                    aria-label="Incomplete"
                  />
                )}
                {!hasMissing &&
                  project.status === "DRAFT" &&
                  step.id !== "review" &&
                  step.id !== "sponsors" && (
                    <Check
                      className="size-3.5 shrink-0 text-primary"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
              </button>
            );
          })}
        </nav>

        <div className="min-w-0 space-y-8 rounded-sm border border-border bg-card/40 p-6">
          {activeStep === "basics" && (
            <BasicsStep
              draft={draft}
              onChange={updateDraft}
              disabled={readOnly}
              fieldError={fieldError}
            />
          )}
          {activeStep === "track" && (
            <TrackLinksStep
              draft={draft}
              onChange={updateDraft}
              mainTracks={mainTracks}
              disabled={readOnly}
              fieldError={fieldError}
            />
          )}
          {activeStep === "media" && (
            <MediaStep
              draft={draft}
              onChange={updateDraft}
              disabled={readOnly}
              fieldError={fieldError}
            />
          )}
          {activeStep === "tech" && (
            <TechContractsStep
              draft={draft}
              onChange={updateDraft}
              disabled={readOnly}
              fieldError={fieldError}
            />
          )}
          {activeStep === "sponsors" && (
            <SponsorTracksStep
              draft={draft}
              onChange={updateDraft}
              sponsorTracks={sponsorTracks}
              disabled={readOnly}
              fieldError={fieldError}
            />
          )}
          {activeStep === "review" && (
            <ReviewSubmitStep
              project={project}
              team={team}
              submissionsOpen={submissionsOpen}
              isDirty={isDirty}
              isSaving={updateMutation.isPending}
              isSubmitting={submitMutation.isPending}
              submitError={submitMutation.error?.message ?? null}
              onJumpToStep={setActiveStep}
              onSaveDraft={handleSaveDraft}
              onConfirmSubmit={handleConfirmSubmit}
            />
          )}

          <div className="flex flex-wrap items-center justify-between gap-3 border-t border-border pt-6">
            <div>
              {prevStep && (
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  onClick={() => setActiveStep(prevStep.id)}
                >
                  <ArrowLeft
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                  <span>{prevStep.label}</span>
                </Button>
              )}
            </div>
            <div className="flex items-center gap-2">
              {!readOnly && nextStep && (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={updateMutation.isPending}
                  aria-busy={updateMutation.isPending}
                  onClick={async () => {
                    if (isDirty) {
                      const ok = await handleSaveDraft();
                      if (!ok) return;
                    }
                    setActiveStep(nextStep.id);
                  }}
                >
                  {updateMutation.isPending && (
                    <Loader2
                      className="size-4 animate-spin"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
                  <span>{isDirty ? "Save & continue" : nextStep.label}</span>
                  <ArrowRight
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Button>
              )}
              {readOnly && nextStep && (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() => setActiveStep(nextStep.id)}
                >
                  <span>{nextStep.label}</span>
                  <ArrowRight
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Button>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

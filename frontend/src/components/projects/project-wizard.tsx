"use client";

import { useEffect, useRef, useState } from "react";
import { useSearchParams } from "next/navigation";
import {
  AlertTriangle,
  ChevronLeft,
  Check,
  Loader2,
  RefreshCw,
  Save,
} from "lucide-react";

import {
  draftToUpdatePayloadWithMaps,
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
import { stripMarkdown } from "@/lib/markdown";
import { submissionShare } from "@/lib/projects/submission-share";
import { cn } from "@/lib/utils";
import type { ProjectDetailDto } from "@/types/api/projects";
import type { TeamDetailDto } from "@/types/api/teams";
import type { TrackDto } from "@/types/api/tracks";

interface ProjectWizardProps {
  project: ProjectDetailDto;
  team: TeamDetailDto;
  tracks: TrackDto[];
  submissionsOpen: boolean;
  onReloadLatest: () => Promise<boolean>;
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
  const [reloadError, setReloadError] = useState<string | null>(null);
  const editVersionRef = useRef(0);
  const [lastIndexMaps, setLastIndexMaps] = useState<{
    galleryIndexMap: number[];
    deploymentIndexMap: number[];
  } | null>(null);

  const updateMutation = useUpdateMyProject();
  const submitMutation = useSubmitMyProject();

  const isDirty = draftOverride !== null;
  const draft = draftOverride ?? projectToDraft(project);
  const draftRef = useRef<ProjectDraftState>(draft);
  useEffect(() => {
    draftRef.current = draft;
  }, [draft]);
  const expectedRevision = revisionOverride ?? project.revision;

  useEffect(() => {
    if (!isDirty) return;
    const handleBeforeUnload = (e: BeforeUnloadEvent) => {
      e.preventDefault();
    };
    window.addEventListener("beforeunload", handleBeforeUnload);
    return () => window.removeEventListener("beforeunload", handleBeforeUnload);
  }, [isDirty]);

  const readOnly = project.status === "DISQUALIFIED" || !submissionsOpen;
  const mainTracks = tracks.filter((t) => t.kind === "MAIN");
  const sponsorTracks = tracks.filter((t) => t.kind === "SPONSOR");

  const updateDraft = (
    patchOrUpdater:
      | Partial<ProjectDraftState>
      | ((prev: ProjectDraftState) => Partial<ProjectDraftState>),
  ) => {
    editVersionRef.current += 1;
    setSavedNotice(false);
    if (updateMutation.error) {
      updateMutation.reset();
    }
    if (submitMutation.error) {
      submitMutation.reset();
    }
    const base = draftRef.current;
    const patch =
      typeof patchOrUpdater === "function"
        ? patchOrUpdater(base)
        : patchOrUpdater;
    const next = { ...base, ...patch };
    draftRef.current = next;
    setDraftOverride(next);
    setRevisionOverride((prev) => prev ?? project.revision);
  };

  const remapServerPath = (candidate: string): string => {
    if (!lastIndexMaps) return candidate;
    const galMatch = /^galleryImages\[(\d+)\](.*)$/.exec(candidate);
    if (galMatch) {
      const serverIdx = Number(galMatch[1]);
      const draftIdx = lastIndexMaps.galleryIndexMap[serverIdx] ?? serverIdx;
      return `galleryImages[${draftIdx}]${galMatch[2]}`;
    }
    const depMatch = /^deployments\[(\d+)\](.*)$/.exec(candidate);
    if (depMatch) {
      const serverIdx = Number(depMatch[1]);
      const draftIdx = lastIndexMaps.deploymentIndexMap[serverIdx] ?? serverIdx;
      return `deployments[${draftIdx}]${depMatch[2]}`;
    }
    return candidate;
  };

  const fieldError = (path: string) => {
    const matchesPath = (rawCandidate: string) => {
      const candidate = remapServerPath(rawCandidate);
      return (
        candidate === path ||
        candidate.startsWith(`${path}[`) ||
        candidate.startsWith(`${path}.`)
      );
    };
    const updateMatches = updateMutation.error?.fields.filter((f) =>
      matchesPath(f.path),
    );
    if (updateMatches && updateMatches.length > 0) {
      return updateMatches.map((f) => f.message).join(" · ");
    }
    const submitMatches = submitMutation.error?.fields.filter((f) =>
      matchesPath(f.path),
    );
    if (submitMatches && submitMatches.length > 0) {
      return submitMatches.map((f) => f.message).join(" · ");
    }
    return undefined;
  };

  const missingByStep = new Set<ProjectStepId>(
    project.completion.missingFields.map((f) => describeMissingField(f).step),
  );
  const errorByStep = new Set<ProjectStepId>();
  for (const field of [
    ...(updateMutation.error?.fields ?? []),
    ...(submitMutation.error?.fields ?? []),
  ]) {
    errorByStep.add(describeMissingField(remapServerPath(field.path)).step);
  }

  const handleSaveDraft = async (): Promise<boolean> => {
    if (readOnly) return true;
    setSavedNotice(false);
    setHasConflict(false);
    setReloadError(null);
    submitMutation.reset();
    const startedEditVersion = editVersionRef.current;
    const { payload, galleryIndexMap, deploymentIndexMap } =
      draftToUpdatePayloadWithMaps(draftRef.current, expectedRevision);
    setLastIndexMaps({ galleryIndexMap, deploymentIndexMap });
    try {
      const updated = await updateMutation.mutateAsync(payload);
      setLastIndexMaps(null);
      if (editVersionRef.current === startedEditVersion) {
        setDraftOverride(null);
        setRevisionOverride(null);
        setSavedNotice(true);
      } else {
        // Keep edits typed while the PATCH was in flight and advance expected revision.
        setRevisionOverride(updated.revision);
      }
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

  const handleReloadAfterConflict = async (): Promise<boolean> => {
    setReloadError(null);
    const ok = await onReloadLatest();
    if (!ok) {
      setReloadError(
        "Unable to reload the latest version. Your unsaved edits are still here, please try again.",
      );
      return false;
    }
    setHasConflict(false);
    setDraftOverride(null);
    setRevisionOverride(null);
    setSavedNotice(false);
    updateMutation.reset();
    submitMutation.reset();
    return true;
  };

  const handleConfirmSubmit = async () => {
    setHasConflict(false);
    try {
      const submitted = await submitMutation.mutateAsync({
        expectedRevision,
      });
      setDraftOverride(null);
      setRevisionOverride(null);
      setSavedNotice(false);
      return {
        name: submitted.name ?? "your project",
        share: submissionShare(
          submitted,
          stripMarkdown((submitted.description ?? "").replace(/^#{1,6}\s+.*$/gm, "")),
        ),
      };
    } catch (err) {
      if (
        typeof err === "object" &&
        err !== null &&
        "status" in err &&
        err.status === 409
      ) {
        setHasConflict(true);
      }
      return null;
    }
  };

  const currentIdx = STEPS.findIndex((s) => s.id === activeStep);
  const prevStep = currentIdx > 0 ? STEPS[currentIdx - 1] : null;
  const nextStep = currentIdx < STEPS.length - 1 ? STEPS[currentIdx + 1] : null;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex flex-wrap items-center gap-3 text-xs">
          <span
            className={cn(
              "rounded-full bg-foreground/10 px-3 py-1 font-medium",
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

          <span className="text-muted-foreground tabular-nums">
            Version {expectedRevision}
          </span>
          {!readOnly && isDirty && (
            <>
              <span className="text-warning">Unsaved changes</span>
            </>
          )}
          {!readOnly && !isDirty && savedNotice && (
            <>
              <span className="inline-flex items-center gap-1 text-primary">
                <Check
                  className="size-3.5"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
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
            disabled={
              updateMutation.isPending || submitMutation.isPending || !isDirty
            }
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

      {project.status === "SUBMITTED" && submissionsOpen && (
        <div className="rounded-xl border border-primary/40 bg-secondary/30 px-4 py-3 text-sm text-foreground">
          Submitted. You can keep updating details until the deadline as long as
          every required field stays complete
        </div>
      )}

      {readOnly && (
        <div className="rounded-xl border border-border bg-card px-4 py-3 text-sm text-muted-foreground">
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
          className="space-y-2 rounded-xl border border-warning/50 bg-card p-4"
        >
          <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <div className="flex items-start gap-2.5 text-sm text-warning">
              <AlertTriangle
                className="mt-0.5 size-4 shrink-0"
                strokeWidth={1.5}
                aria-hidden="true"
              />
              <span>
                A teammate saved a newer version of this project. Reload to get
                their latest changes before saving again.
              </span>
            </div>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => void handleReloadAfterConflict()}
            >
              <RefreshCw
                className="size-4"
                strokeWidth={1.5}
                aria-hidden="true"
              />
              <span>Reload latest</span>
            </Button>
          </div>
          {reloadError && (
            <p className="text-xs text-destructive">{reloadError}</p>
          )}
        </div>
      )}

      {updateMutation.error && !hasConflict && (
        <div
          role="alert"
          className="rounded-xl border border-destructive/50 bg-card px-4 py-3 text-sm text-destructive"
        >
          {updateMutation.error.message}
        </div>
      )}

      <div className="grid gap-8 lg:grid-cols-[16rem_minmax(0,1fr)] lg:gap-20">
        <nav aria-label="Submission steps" className="steps">
          <p className="hidden px-3 pb-3 text-sm text-muted-foreground lg:block">
            Step {currentIdx + 1} of {STEPS.length}
          </p>
          {STEPS.map((step) => {
            const active = activeStep === step.id;
            const hasError = step.id !== "review" && errorByStep.has(step.id);
            const hasMissing =
              project.status === "DRAFT" &&
              step.id !== "review" &&
              missingByStep.has(step.id);
            const showCompleteCheck =
              !hasError &&
              !hasMissing &&
              !readOnly &&
              step.id !== "review" &&
              step.id !== "sponsors";

            return (
              <button
                key={step.id}
                type="button"
                aria-current={active ? "step" : undefined}
                disabled={updateMutation.isPending || submitMutation.isPending}
                onClick={() => setActiveStep(step.id)}
                className={cn(
                  "flex h-10 w-full items-center justify-between rounded-xl px-3 text-left text-sm transition-colors",
                  active
                    ? "bg-card font-medium text-foreground"
                    : "text-muted-foreground hover:bg-card/50 hover:text-foreground",
                )}
              >
                <span className="flex items-center gap-2.5 truncate">
                  <span className="font-mono text-xs text-muted-foreground tabular-nums">
                    {step.index}
                  </span>
                  <span className="truncate">{step.label}</span>
                </span>
                {hasError && (
                  <span
                    className="size-1.5 shrink-0 rounded-full bg-destructive"
                    aria-label="Has validation error"
                  />
                )}
                {!hasError && hasMissing && (
                  <span
                    className="size-1.5 shrink-0 rounded-full bg-warning"
                    aria-label="Incomplete"
                  />
                )}
                {showCompleteCheck && (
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

        <div className="editor-sheet min-w-0 space-y-8">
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
              allowClearMainTrack={project.status === "DRAFT"}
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
              hasConflict={hasConflict}
              reloadError={reloadError}
              onReloadLatest={handleReloadAfterConflict}
              onJumpToStep={setActiveStep}
              onSaveDraft={handleSaveDraft}
              onConfirmSubmit={handleConfirmSubmit}
            />
          )}

          <div className="flex flex-wrap items-center justify-between gap-3 pt-3">
            <div>
              {prevStep && (
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  disabled={
                    updateMutation.isPending || submitMutation.isPending
                  }
                  onClick={() => setActiveStep(prevStep.id)}
                >
                  <ChevronLeft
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
                  variant="default"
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
                  <span>{isDirty ? "Save & continue" : "Continue"}</span>
                </Button>
              )}
              {readOnly && nextStep && (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={
                    updateMutation.isPending || submitMutation.isPending
                  }
                  onClick={() => setActiveStep(nextStep.id)}
                >
                  <span>{nextStep.label}</span>
                </Button>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { useSearchParams } from "next/navigation";
import {
  AlertTriangle,
  ChevronLeft,
  Check,
  Eye,
  Loader2,
  RefreshCw,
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
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  useSubmitMyProject,
  useUpdateMyProject,
} from "@/hooks/mutations/use-project-mutations";
import { useUploadImage } from "@/hooks/mutations/use-upload-image";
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
  const [uploading, setUploading] = useState(false);
  const [stagedLogo, setStagedLogo] = useState<File | null>(null);
  const [stagedCover, setStagedCover] = useState<File | null>(null);
  const [stagedGallery, setStagedGallery] = useState<(File | null)[]>([]);
  const [mediaUploadError, setMediaUploadError] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState(false);
  const [hasConflict, setHasConflict] = useState(false);
  const [reloadError, setReloadError] = useState<string | null>(null);
  const [pendingStep, setPendingStep] = useState<ProjectStepId | null>(null);
  const editVersionRef = useRef(0);
  const [lastIndexMaps, setLastIndexMaps] = useState<{
    galleryIndexMap: number[];
    deploymentIndexMap: number[];
  } | null>(null);

  const updateMutation = useUpdateMyProject();
  const submitMutation = useSubmitMyProject();
  const uploadImageMutation = useUploadImage();

  const hasStagedMedia =
    stagedLogo !== null ||
    stagedCover !== null ||
    stagedGallery.some((f) => f !== null);
  const draft = draftOverride ?? projectToDraft(project);
  const expectedRevision = revisionOverride ?? project.revision;
  const isDirty =
    hasStagedMedia ||
    (draftOverride !== null &&
      JSON.stringify(draftToUpdatePayloadWithMaps(draftOverride, expectedRevision).payload) !==
        JSON.stringify(
          draftToUpdatePayloadWithMaps(projectToDraft(project), expectedRevision)
            .payload,
        ));
  const draftRef = useRef<ProjectDraftState>(draft);
  useEffect(() => {
    draftRef.current = draft;
  }, [draft]);

  useEffect(() => {
    if (!isDirty && !uploading) return;
    const handleBeforeUnload = (e: BeforeUnloadEvent) => {
      e.preventDefault();
    };
    window.addEventListener("beforeunload", handleBeforeUnload);
    return () => window.removeEventListener("beforeunload", handleBeforeUnload);
  }, [isDirty, uploading]);

  const readOnly = project.status === "DISQUALIFIED" || !submissionsOpen;
  const busy = uploading || updateMutation.isPending || submitMutation.isPending;
  const mainTracks = tracks.filter((t) => t.kind === "MAIN");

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

  const missingByStep = new Set<ProjectStepId>();
  if (
    draft.name.trim().length < 3 ||
    !draft.tagline.trim() ||
    !draft.description.trim() ||
    !draft.howItsMade.trim()
  ) {
    missingByStep.add("basics");
  }
  if (
    !draft.mainTrackId.trim() ||
    !draft.sourceCodeUrl.trim() ||
    !draft.liveDemoUrl.trim()
  ) {
    missingByStep.add("track");
  }
  const effectiveGalleryCount = draft.galleryImages.filter(
    (img, idx) => Boolean(img.url.trim()) || Boolean(stagedGallery[idx]),
  ).length;
  if (
    !(draft.logoUrl.trim() || stagedLogo) ||
    !(draft.coverImageUrl.trim() || stagedCover) ||
    effectiveGalleryCount < 3 ||
    !draft.demoVideoUrl.trim()
  ) {
    missingByStep.add("media");
  }
  if (draft.techStack.languages.length === 0 || draft.chains.length === 0) {
    missingByStep.add("tech");
  }
  if (
    draft.sponsorApplications.some(
      (app) =>
        !app.integrationExplanation.trim() ||
        app.codeReferenceUrls.filter((u) => u.trim()).length === 0 ||
        app.feedbackRating === null ||
        !app.feedbackComment.trim(),
    )
  ) {
    missingByStep.add("sponsors");
  }
  const savedDraft = projectToDraft(project);
  const dirtyByStep = new Set<ProjectStepId>();
  if (
    draft.name.trim() !== savedDraft.name.trim() ||
    draft.tagline.trim() !== savedDraft.tagline.trim() ||
    draft.description.trim() !== savedDraft.description.trim() ||
    draft.howItsMade.trim() !== savedDraft.howItsMade.trim()
  ) {
    dirtyByStep.add("basics");
  }
  if (
    draft.mainTrackId.trim() !== savedDraft.mainTrackId.trim() ||
    draft.sourceCodeUrl.trim() !== savedDraft.sourceCodeUrl.trim() ||
    draft.liveDemoUrl.trim() !== savedDraft.liveDemoUrl.trim() ||
    draft.pitchDeckUrl.trim() !== savedDraft.pitchDeckUrl.trim()
  ) {
    dirtyByStep.add("track");
  }
  if (
    hasStagedMedia ||
    draft.logoUrl.trim() !== savedDraft.logoUrl.trim() ||
    draft.coverImageUrl.trim() !== savedDraft.coverImageUrl.trim() ||
    draft.demoVideoUrl.trim() !== savedDraft.demoVideoUrl.trim() ||
    JSON.stringify(draft.galleryImages) !== JSON.stringify(savedDraft.galleryImages)
  ) {
    dirtyByStep.add("media");
  }
  if (
    JSON.stringify(draft.techStack) !== JSON.stringify(savedDraft.techStack) ||
    JSON.stringify(draft.chains) !== JSON.stringify(savedDraft.chains) ||
    JSON.stringify(draft.deployments) !== JSON.stringify(savedDraft.deployments)
  ) {
    dirtyByStep.add("tech");
  }
  if (
    JSON.stringify(draft.sponsorApplications) !==
    JSON.stringify(savedDraft.sponsorApplications)
  ) {
    dirtyByStep.add("sponsors");
  }

  const errorByStep = new Set<ProjectStepId>();
  for (const field of [
    ...(updateMutation.error?.fields ?? []),
    ...(submitMutation.error?.fields ?? []),
  ]) {
    errorByStep.add(describeMissingField(remapServerPath(field.path)).step);
  }

  const clearStagedMedia = () => {
    setStagedLogo(null);
    setStagedCover(null);
    setStagedGallery([]);
    setMediaUploadError(null);
  };

  const handleSaveDraft = async (): Promise<boolean> => {
    if (uploading) return false;
    if (readOnly) return true;
    setSavedNotice(false);
    setHasConflict(false);
    setReloadError(null);
    setMediaUploadError(null);
    submitMutation.reset();

    let nextDraft = draftRef.current;
    if (hasStagedMedia) {
      setUploading(true);
      try {
        let logoUrl = nextDraft.logoUrl;
        let coverImageUrl = nextDraft.coverImageUrl;
        const galleryImages = nextDraft.galleryImages.map((img) => ({ ...img }));
        const nextStagedGallery = [...stagedGallery];

        if (stagedLogo) {
          const uploaded = await uploadImageMutation.mutateAsync(stagedLogo);
          logoUrl = uploaded.url;
          setStagedLogo(null);
        }
        if (stagedCover) {
          const uploaded = await uploadImageMutation.mutateAsync(stagedCover);
          coverImageUrl = uploaded.url;
          setStagedCover(null);
        }
        for (let i = 0; i < galleryImages.length; i += 1) {
          const file = nextStagedGallery[i];
          if (!file) continue;
          const uploaded = await uploadImageMutation.mutateAsync(file);
          galleryImages[i] = { ...galleryImages[i], url: uploaded.url };
          nextStagedGallery[i] = null;
          setStagedGallery([...nextStagedGallery]);
        }

        nextDraft = {
          ...nextDraft,
          logoUrl,
          coverImageUrl,
          galleryImages,
        };
        draftRef.current = nextDraft;
        setDraftOverride(nextDraft);
      } catch (err) {
        setMediaUploadError(
          err instanceof Error ? err.message : "Image upload failed",
        );
        return false;
      } finally {
        setUploading(false);
      }
    }

    const startedEditVersion = editVersionRef.current;
    const { payload, galleryIndexMap, deploymentIndexMap } =
      draftToUpdatePayloadWithMaps(nextDraft, expectedRevision);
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
    clearStagedMedia();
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

  const requestStepChange = (target: ProjectStepId) => {
    if (target === activeStep) return;
    setActiveStep(target);
  };

  const handleDiscardAndSwitch = () => {
    if (!pendingStep) return;
    const target = pendingStep;
    setDraftOverride(null);
    setRevisionOverride(null);
    clearStagedMedia();
    setHasConflict(false);
    setReloadError(null);
    updateMutation.reset();
    submitMutation.reset();
    setPendingStep(null);
    setActiveStep(target);
  };

  const handleSaveAndSwitch = async () => {
    if (!pendingStep) return;
    const target = pendingStep;
    const ok = await handleSaveDraft();
    setPendingStep(null);
    if (ok) {
      setActiveStep(target);
    }
  };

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

        {project.status === "SUBMITTED" && (
          <Link
            href="/participant/project/preview"
            className="inline-flex h-8 items-center gap-1.5 rounded-full border border-border bg-card/60 px-3.5 text-xs font-medium text-foreground transition-colors hover:border-primary/50 hover:text-primary"
          >
            <Eye className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
            <span>Preview submitted version</span>
          </Link>
        )}
      </div>

      {project.status === "SUBMITTED" && project.hasUnpublishedChanges && (
        <div className="rounded-xl border border-warning/40 bg-warning/10 px-4 py-3 text-sm text-warning">
          Judges and sponsors still see your last submitted version (v
          {project.submittedRevision ?? project.revision}). Resubmit on Review
          &amp; submit when you’re ready to publish your edits.
        </div>
      )}

      {project.status === "SUBMITTED" &&
        !project.hasUnpublishedChanges &&
        submissionsOpen && (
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
              disabled={uploading}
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

      {mediaUploadError && (
        <div
          role="alert"
          className="rounded-xl border border-destructive/50 bg-card px-4 py-3 text-sm text-destructive"
        >
          {mediaUploadError}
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
            const hasUnsaved = step.id !== "review" && dirtyByStep.has(step.id);
            const hasMissing =
              !readOnly && step.id !== "review" && missingByStep.has(step.id);
            const showCompleteCheck =
              !hasError &&
              !hasUnsaved &&
              !hasMissing &&
              !readOnly &&
              step.id !== "review" &&
              (step.id !== "sponsors" || draft.sponsorApplications.length > 0);

            return (
              <button
                key={step.id}
                type="button"
                aria-current={active ? "step" : undefined}
                disabled={busy}
                onClick={() => requestStepChange(step.id)}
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
                <span className="flex shrink-0 items-center gap-1.5">
                  {hasError && (
                    <span className="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-destructive/15 px-2 py-0.5 text-[11px] font-medium text-destructive">
                      <span
                        className="size-1.5 rounded-full bg-destructive"
                        aria-hidden="true"
                      />
                      Error
                    </span>
                  )}
                  {hasUnsaved && (
                    <span className="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-info/15 px-2 py-0.5 text-[11px] font-medium text-info">
                      <span
                        className="size-1.5 rounded-full bg-info"
                        aria-hidden="true"
                      />
                      Unsaved
                    </span>
                  )}
                  {hasMissing && (
                    <span className="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-warning/15 px-2 py-0.5 text-[11px] font-medium text-warning">
                      <span
                        className="size-1.5 rounded-full bg-warning"
                        aria-hidden="true"
                      />
                      Pending
                    </span>
                  )}
                  {showCompleteCheck && (
                    <Check
                      className="size-3.5 shrink-0 text-primary"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
                </span>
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
              uploading={uploading}
              onBusy={setUploading}
              draft={draft}
              stagedLogo={stagedLogo}
              stagedCover={stagedCover}
              stagedGallery={stagedGallery}
              onChange={updateDraft}
              onStageLogo={(file) => {
                setMediaUploadError(null);
                setSavedNotice(false);
                setStagedLogo(file);
                setRevisionOverride((prev) => prev ?? project.revision);
              }}
              onStageCover={(file) => {
                setMediaUploadError(null);
                setSavedNotice(false);
                setStagedCover(file);
                setRevisionOverride((prev) => prev ?? project.revision);
              }}
              onStageGallery={(index, file) => {
                setMediaUploadError(null);
                setSavedNotice(false);
                setStagedGallery((prev) => {
                  const next = [...prev];
                  next[index] = file;
                  return next;
                });
                setRevisionOverride((prev) => prev ?? project.revision);
              }}
              onAddGallery={(file) => {
                setMediaUploadError(null);
                setSavedNotice(false);
                const nextIndex = draftRef.current.galleryImages.length;
                setStagedGallery((prev) => {
                  const next = [...prev];
                  next[nextIndex] = file;
                  return next;
                });
                updateDraft((prev) => ({
                  galleryImages: [
                    ...prev.galleryImages,
                    { url: "", caption: "" },
                  ],
                }));
              }}
              onRemoveGallery={(index) => {
                setMediaUploadError(null);
                setStagedGallery((prev) => prev.filter((_, i) => i !== index));
                updateDraft((prev) => ({
                  galleryImages: prev.galleryImages.filter(
                    (_, i) => i !== index,
                  ),
                }));
              }}
              disabled={readOnly || updateMutation.isPending}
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
              onJumpToStep={requestStepChange}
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
                  disabled={busy}
                  onClick={() => requestStepChange(prevStep.id)}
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
                  disabled={uploading || updateMutation.isPending}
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
                  disabled={busy}
                  onClick={() => setActiveStep(nextStep.id)}
                >
                  <span>{nextStep.label}</span>
                </Button>
              )}
            </div>
          </div>
        </div>
      </div>

      <Dialog
        open={pendingStep !== null}
        onOpenChange={(open) => {
          if (!open && !updateMutation.isPending) setPendingStep(null);
        }}
      >
        <DialogContent className="rounded-2xl">
          <DialogHeader>
            <DialogTitle>Save changes before leaving?</DialogTitle>
            <DialogDescription>
              You have unsaved edits in{" "}
              <span className="font-medium text-foreground">
                {STEPS[currentIdx]?.label}
              </span>
              . Save them before switching to{" "}
              <span className="font-medium text-foreground">
                {STEPS.find((s) => s.id === pendingStep)?.label}
              </span>
              , or discard your edits.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter className="gap-2 sm:gap-2">
            <Button
              type="button"
              variant="ghost"
              size="sm"
              disabled={updateMutation.isPending}
              onClick={() => setPendingStep(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={updateMutation.isPending}
              onClick={handleDiscardAndSwitch}
              className="text-destructive hover:border-destructive/60"
            >
              Discard
            </Button>
            <Button
              type="button"
              size="sm"
              disabled={uploading || updateMutation.isPending}
              aria-busy={updateMutation.isPending}
              onClick={() => void handleSaveAndSwitch()}
            >
              {updateMutation.isPending && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Save &amp; switch</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

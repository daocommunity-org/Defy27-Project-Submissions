"use client";

import { useState } from "react";

import { TagListInput } from "@/components/projects/tag-list-input";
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
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";
import type {
  DraftSponsorApp,
  ProjectDraftState,
} from "@/components/projects/draft-state";
import type { TrackDto } from "@/types/api/tracks";

interface SponsorTracksStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  sponsorTracks: TrackDto[];
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

const RATINGS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

export function SponsorTracksStep({
  draft,
  onChange,
  sponsorTracks,
  disabled,
  fieldError,
}: SponsorTracksStepProps) {
  const [removeTrack, setRemoveTrack] = useState<{
    id: string;
    name: string;
  } | null>(null);

  const removeApplication = (trackId: string) => {
    onChange({
      sponsorApplications: draft.sponsorApplications.filter(
        (app) => app.trackId !== trackId,
      ),
    });
  };

  const toggleTrack = (track: TrackDto) => {
    const existing = draft.sponsorApplications.find(
      (app) => app.trackId === track.id,
    );
    if (existing) {
      const hasContent =
        Boolean(existing.integrationExplanation.trim()) ||
        existing.codeReferenceUrls.length > 0 ||
        existing.feedbackRating !== null ||
        Boolean(existing.feedbackComment.trim());
      if (hasContent) {
        setRemoveTrack({ id: track.id, name: track.name });
      } else {
        removeApplication(track.id);
      }
    } else if (draft.sponsorApplications.length < 10) {
      onChange({
        sponsorApplications: [
          ...draft.sponsorApplications,
          {
            trackId: track.id,
            integrationExplanation: "",
            codeReferenceUrls: [],
            feedbackRating: null,
            feedbackComment: "",
          },
        ],
      });
    }
  };

  const updateApp = (trackId: string, patch: Partial<DraftSponsorApp>) => {
    onChange({
      sponsorApplications: draft.sponsorApplications.map((app) =>
        app.trackId === trackId ? { ...app, ...patch } : app,
      ),
    });
  };

  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h2 className="text-lg font-medium text-foreground">
          Sponsor tracks{" "}
          <span className="text-sm font-normal text-muted-foreground">
            (optional)
          </span>
        </h2>
        <p className="text-sm text-muted-foreground">
          Opt into sponsor bounties you integrated with. Each selected track requires an explanation, code links, and product feedback before submitting
        </p>
      </div>

      {fieldError("sponsorApplications") && (
        <p role="alert" className="text-xs text-destructive">
          {fieldError("sponsorApplications")}
        </p>
      )}

      {draft.sponsorApplications
        .filter((app) => !sponsorTracks.some((t) => t.id === app.trackId))
        .map((orphan) => {
          const orphanIdx = draft.sponsorApplications.findIndex(
            (a) => a.trackId === orphan.trackId,
          );
          return (
            <div
              key={orphan.trackId}
              className="flex flex-wrap items-center justify-between gap-3 rounded-sm border border-warning/50 bg-card p-4"
            >
              <div className="min-w-0 space-y-1">
                <p className="text-sm font-medium text-foreground">
                  Unavailable sponsor track
                </p>
                <p className="font-mono text-xs text-muted-foreground">
                  Track ID: {orphan.trackId}
                </p>
                {fieldError(`sponsorApplications[${orphanIdx}].trackId`) && (
                  <p role="alert" className="text-xs text-destructive">
                    {fieldError(`sponsorApplications[${orphanIdx}].trackId`)}
                  </p>
                )}
              </div>
              {!disabled && (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() => removeApplication(orphan.trackId)}
                  className="text-destructive hover:border-destructive/60"
                >
                  Remove
                </Button>
              )}
            </div>
          );
        })}

      {sponsorTracks.length === 0 ? (
        <div className="rounded-sm border border-border bg-card p-6 text-sm text-muted-foreground">
          No sponsor tracks are published yet
        </div>
      ) : (
        <div className="divide-y divide-border border-y border-border">
          {sponsorTracks.map((track) => {
            const appIndex = draft.sponsorApplications.findIndex(
              (a) => a.trackId === track.id,
            );
            const app =
              appIndex >= 0 ? draft.sponsorApplications[appIndex] : null;
            const prefix = `sponsorApplications[${appIndex}]`;

            return (
              <div
                key={track.id}
                className={cn(
                  "transition-colors",
                  app && "border-l-2 border-l-primary pl-4",
                )}
              >
                <div className="flex flex-col gap-3 py-4 sm:flex-row sm:items-center sm:justify-between">
                  <div className="min-w-0 space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <h3 className="text-sm font-medium text-foreground">
                        {track.name}
                      </h3>
                      {track.sponsor && (
                        <span className="font-mono text-xs text-muted-foreground">
                          {track.sponsor.name}
                        </span>
                      )}
                    </div>
                    {track.description && (
                      <p className="text-xs text-muted-foreground">
                        {track.description}
                      </p>
                    )}
                    {track.prizes.length > 0 && (
                      <div className="flex flex-wrap gap-x-3 gap-y-1 font-mono text-[11px] text-muted-foreground tabular-nums">
                        {track.prizes.map((p) => (
                          <span key={p.id}>
                            {p.prizeName}: {p.prize}
                          </span>
                        ))}
                      </div>
                    )}
                  </div>

                  <button
                    type="button"
                    disabled={
                      disabled ||
                      (!app && draft.sponsorApplications.length >= 10)
                    }
                    aria-pressed={Boolean(app)}
                    onClick={() => toggleTrack(track)}
                    className={cn(
                      "h-9 shrink-0 rounded-sm border px-4 text-xs font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-50",
                      app
                        ? "border-primary bg-primary text-primary-foreground"
                        : "border-border bg-card text-foreground hover:border-foreground/40",
                    )}
                  >
                    {app ? "Applied" : "Apply"}
                  </button>
                </div>

                {app && (
                  <div className="space-y-5 border-t border-border p-4">
                    {fieldError(`${prefix}.trackId`) && (
                      <p role="alert" className="text-xs text-destructive">
                        {fieldError(`${prefix}.trackId`)}
                      </p>
                    )}
                    <div className="space-y-2">
                      <Label htmlFor={`sp-exp-${track.id}`}>
                        How you integrated {track.sponsor?.name ?? track.name}
                      </Label>
                      <Textarea
                        id={`sp-exp-${track.id}`}
                        rows={4}
                        maxLength={5000}
                        disabled={disabled}
                        value={app.integrationExplanation}
                        aria-invalid={Boolean(
                          fieldError(`${prefix}.integrationExplanation`),
                        )}
                        placeholder="Explain why you applied and which APIs, contracts, or SDK features you used"
                        onChange={(e) =>
                          updateApp(track.id, {
                            integrationExplanation: e.target.value,
                          })
                        }
                      />
                      {fieldError(`${prefix}.integrationExplanation`) && (
                        <p role="alert" className="text-xs text-destructive">
                          {fieldError(`${prefix}.integrationExplanation`)}
                        </p>
                      )}
                    </div>

                    <TagListInput
                      id={`sp-urls-${track.id}`}
                      label="Code reference links"
                      placeholder="https://github.com/org/repo/blob/main/..."
                      values={app.codeReferenceUrls}
                      onChange={(urls) =>
                        updateApp(track.id, { codeReferenceUrls: urls })
                      }
                      maxItems={5}
                      maxLength={2048}
                      disabled={disabled}
                      mono
                      splitOnComma={false}
                      error={fieldError(`${prefix}.codeReferenceUrls`)}
                      hint="Link directly to the files or module using this sponsor"
                    />

                    <div className="space-y-2">
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-sm font-medium text-foreground">
                          Developer experience rating
                        </span>
                        <span className="font-mono text-xs text-muted-foreground tabular-nums">
                          {app.feedbackRating ? `${app.feedbackRating}/10` : "Required"}
                        </span>
                      </div>
                      <div
                        className="grid grid-cols-5 gap-1.5 sm:grid-cols-10"
                        role="group"
                        aria-label={`Rating for ${track.name}`}
                      >
                        {RATINGS.map((score) => {
                          const active = app.feedbackRating === score;
                          return (
                            <button
                              key={score}
                              type="button"
                              disabled={disabled}
                              aria-pressed={active}
                              onClick={() =>
                                updateApp(track.id, { feedbackRating: score })
                              }
                              className={cn(
                                "h-9 rounded-sm border font-mono text-xs tabular-nums transition-colors disabled:cursor-not-allowed disabled:opacity-50",
                                active
                                  ? "border-primary bg-primary font-medium text-primary-foreground"
                                  : "border-border bg-background text-muted-foreground hover:border-foreground/40 hover:text-foreground",
                              )}
                            >
                              {score}
                            </button>
                          );
                        })}
                      </div>
                      {fieldError(`${prefix}.feedbackRating`) && (
                        <p role="alert" className="text-xs text-destructive">
                          {fieldError(`${prefix}.feedbackRating`)}
                        </p>
                      )}
                    </div>

                    <div className="space-y-2">
                      <Label htmlFor={`sp-fb-${track.id}`}>
                        Feedback and suggestions
                      </Label>
                      <Textarea
                        id={`sp-fb-${track.id}`}
                        rows={3}
                        maxLength={2000}
                        disabled={disabled}
                        value={app.feedbackComment}
                        aria-invalid={Boolean(
                          fieldError(`${prefix}.feedbackComment`),
                        )}
                        placeholder="Share what worked well and what could be improved in their docs or tooling"
                        onChange={(e) =>
                          updateApp(track.id, {
                            feedbackComment: e.target.value,
                          })
                        }
                      />
                      {fieldError(`${prefix}.feedbackComment`) && (
                        <p role="alert" className="text-xs text-destructive">
                          {fieldError(`${prefix}.feedbackComment`)}
                        </p>
                      )}
                    </div>
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}

      <Dialog
        open={removeTrack !== null}
        onOpenChange={(open) => {
          if (!open) setRemoveTrack(null);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Remove sponsor track?</DialogTitle>
            <DialogDescription>
              This removes your application and feedback for{" "}
              {removeTrack?.name ?? "this track"} from your draft. Save your draft afterward to apply it.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              onClick={() => setRemoveTrack(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              onClick={() => {
                if (removeTrack) removeApplication(removeTrack.id);
                setRemoveTrack(null);
              }}
            >
              Remove
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

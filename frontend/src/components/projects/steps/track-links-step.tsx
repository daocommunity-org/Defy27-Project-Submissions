"use client";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { cn } from "@/lib/utils";
import type { ProjectDraftState } from "@/components/projects/draft-state";
import type { TrackDto } from "@/types/api/tracks";

interface TrackLinksStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  mainTracks: TrackDto[];
  allowClearMainTrack?: boolean;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

export function TrackLinksStep({
  draft,
  onChange,
  mainTracks,
  allowClearMainTrack = false,
  disabled,
  fieldError,
}: TrackLinksStepProps) {
  return (
    <div className="space-y-8">
      <div className="space-y-1">
        <h2 className="text-lg font-medium text-foreground">Track and links</h2>
        <p className="text-sm text-muted-foreground">
          Choose your main hackathon track and attach your repository and live links
        </p>
      </div>

      <fieldset className="space-y-3" disabled={disabled}>
        <legend className="text-sm font-medium text-foreground">
          Main track
        </legend>

        {mainTracks.length === 0 ? (
          <p className="rounded-xl border border-border/60 bg-background/40 p-4 text-sm text-muted-foreground backdrop-blur-md">
            Main tracks have not been published yet
          </p>
        ) : (
          <div className="grid gap-3 sm:grid-cols-3">
            {mainTracks.map((track) => {
              const selected = draft.mainTrackId === track.id;
              return (
                <button
                  key={track.id}
                  type="button"
                  disabled={disabled}
                  aria-pressed={selected}
                  onClick={() =>
                    onChange({
                      mainTrackId:
                        selected && allowClearMainTrack ? "" : track.id,
                    })
                  }
                  className={cn(
                    "flex items-center justify-between gap-3 rounded-xl border px-4 py-3.5 text-left backdrop-blur-md transition-colors disabled:cursor-not-allowed disabled:opacity-50",
                    selected
                      ? "border-primary/70 bg-background/70 text-foreground"
                      : "border-border/60 bg-background/40 text-muted-foreground hover:border-foreground/30 hover:bg-background/60 hover:text-foreground",
                  )}
                >
                  <span className="text-sm font-medium">{track.name}</span>
                  <span
                    className={cn(
                      "size-2 shrink-0 rounded-full transition-colors",
                      selected
                        ? "bg-primary"
                        : "border border-border/80 bg-transparent",
                    )}
                    aria-hidden="true"
                  />
                </button>
              );
            })}
          </div>
        )}
        {fieldError("mainTrackId") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("mainTrackId")}
          </p>
        )}
      </fieldset>

      <div className="space-y-4 border-t border-border pt-6">
        <div className="space-y-2">
          <Label htmlFor="project-source-code-url">Source code URL</Label>
          <Input
            id="project-source-code-url"
            type="url"
            maxLength={2048}
            disabled={disabled}
            value={draft.sourceCodeUrl}
            aria-invalid={Boolean(fieldError("sourceCodeUrl"))}
            placeholder="https://github.com/org/repo"
            onChange={(e) => onChange({ sourceCodeUrl: e.target.value })}
          />
          {fieldError("sourceCodeUrl") && (
            <p role="alert" className="text-xs text-destructive">
              {fieldError("sourceCodeUrl")}
            </p>
          )}
        </div>

        <div className="grid gap-4 sm:grid-cols-2">
          <div className="space-y-2">
            <Label htmlFor="project-live-demo-url">Live demo URL</Label>
            <Input
              id="project-live-demo-url"
              type="url"
              maxLength={2048}
              disabled={disabled}
              value={draft.liveDemoUrl}
              aria-invalid={Boolean(fieldError("liveDemoUrl"))}
              placeholder="https://app.example.com"
              onChange={(e) => onChange({ liveDemoUrl: e.target.value })}
            />
            {fieldError("liveDemoUrl") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("liveDemoUrl")}
              </p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="project-pitch-deck-url">
              Pitch deck URL{" "}
              <span className="font-normal text-muted-foreground">
                (optional)
              </span>
            </Label>
            <Input
              id="project-pitch-deck-url"
              type="url"
              maxLength={2048}
              disabled={disabled}
              value={draft.pitchDeckUrl}
              aria-invalid={Boolean(fieldError("pitchDeckUrl"))}
              placeholder="https://drive.google.com/..."
              onChange={(e) => onChange({ pitchDeckUrl: e.target.value })}
            />
            {!fieldError("pitchDeckUrl") && (
              <p className="text-xs text-muted-foreground">
                Public Google Drive or Google Slides link
              </p>
            )}
            {fieldError("pitchDeckUrl") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("pitchDeckUrl")}
              </p>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

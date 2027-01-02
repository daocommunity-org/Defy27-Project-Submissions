"use client";

import { useState } from "react";
import { Loader2 } from "lucide-react";
import type { ProjectDraftState } from "@/components/projects/draft-state";
import { EntryRow } from "@/components/projects/entry-row";
import { SponsorApplicationFields } from "@/components/projects/sponsor-application-fields";
import { Button } from "@/components/ui/button";
import { SimpleSelect } from "@/components/ui/simple-select";
import { Skeleton } from "@/components/ui/skeleton";
import { useTracks } from "@/hooks/queries/use-tracks";

interface SponsorTracksStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

export function SponsorTracksStep({
  draft,
  onChange,
  disabled,
  fieldError,
}: SponsorTracksStepProps) {
  const tracks = useTracks("SPONSOR");
  const apps = draft.sponsorApplications;
  const [expanded, setExpanded] = useState<string | null>(
    apps[0]?.trackId ?? null,
  );
  const names = new Map(
    tracks.data?.items
      .filter((track) => track.kind === "SPONSOR")
      .map((t) => [t.id, t.name]),
  );
  const options = Array.from(names, ([value, label]) => ({
    value,
    label,
  })).filter((option) => !apps.some((app) => app.trackId === option.value));
  const add = (id: string) => {
    if (
      disabled ||
      apps.length >= 10 ||
      !options.some((option) => option.value === id)
    )
      return;
    onChange({
      sponsorApplications: [
        ...apps,
        {
          trackId: id,
          integrationExplanation: "",
          codeReferenceUrls: [],
          feedbackRating: null,
          feedbackComment: "",
        },
      ],
    });
    setExpanded(id);
  };
  return (
    <div className="@container space-y-6">
      <header className="space-y-1">
        <h2 className="text-lg font-medium">
          Sponsor tracks{" "}
          <span className="text-sm font-normal text-muted-foreground">
            (optional)
          </span>
        </h2>
        <p className="text-sm text-muted-foreground">
          Choose a track if you used the sponsor’s tools in your project.
        </p>
      </header>
      {tracks.isPending ? (
        <div
          aria-busy="true"
          aria-label="Loading sponsor tracks"
          className="space-y-2"
        >
          <Skeleton className="h-10 w-full bg-foreground/10" />
        </div>
      ) : tracks.isError && !tracks.data ? (
        <div
          role="alert"
          className="flex flex-wrap items-center justify-between gap-3 text-sm"
        >
          Couldn’t load sponsor tracks.
          <Button
            variant="outline"
            disabled={tracks.isFetching}
            aria-busy={tracks.isFetching}
            onClick={() => void tracks.refetch()}
          >
            {tracks.isFetching && (
              <Loader2 className="animate-spin" strokeWidth={1.5} />
            )}
            Retry
          </Button>
        </div>
      ) : (
        <>
          {!disabled && apps.length < 10 && options.length > 0 && (
            <div className="space-y-2">
              <SimpleSelect
                id="sponsor-picker"
                ariaLabel="Sponsor track"
                className="w-full min-w-0"
                contentClassName="w-(--anchor-width) [&_[data-slot=select-item]>span]:whitespace-normal [&_[data-slot=select-item]>span]:wrap-anywhere"
                value=""
                options={options}
                placeholder={
                  apps.length ? "Add another track" : "Select a track"
                }
                onValueChange={add}
              />
            </div>
          )}
          {!apps.length && (disabled || !options.length) && (
            <p className="text-sm text-muted-foreground">
              {disabled
                ? "No sponsor tracks selected"
                : "No sponsor tracks are available yet"}
            </p>
          )}
          {apps.length === 10 && (
            <p className="text-sm text-muted-foreground">
              You’ve selected the maximum of 10 tracks.
            </p>
          )}
          <div>
            {apps.map((app, index) => {
              const prefix = `sponsorApplications[${index}]`;
              const name = names.get(app.trackId);
              return (
                <EntryRow
                  key={app.trackId}
                  name={name ?? "Unavailable track"}
                  expanded={expanded === app.trackId}
                  toggle={() =>
                    setExpanded(expanded === app.trackId ? null : app.trackId)
                  }
                  error={fieldError(prefix)}
                  onRemove={
                    disabled
                      ? undefined
                      : () => {
                          const remaining = apps.filter(
                            (item) => item.trackId !== app.trackId,
                          );
                          onChange({ sponsorApplications: remaining });
                          if (expanded === app.trackId)
                            setExpanded(remaining[0]?.trackId ?? null);
                        }
                  }
                >
                  {fieldError(`${prefix}.trackId`) && (
                    <p role="alert" className="text-xs text-destructive">
                      {fieldError(`${prefix}.trackId`)}
                    </p>
                  )}
                  <SponsorApplicationFields
                    app={app}
                    index={index}
                    disabled={disabled || !name}
                    fieldError={fieldError}
                    update={(patch) =>
                      onChange({
                        sponsorApplications: apps.map((item) =>
                          item.trackId === app.trackId
                            ? { ...item, ...patch }
                            : item,
                        ),
                      })
                    }
                  />
                </EntryRow>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}

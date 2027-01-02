"use client";

import { useState, type FormEvent } from "react";
import { Loader2, Plus, Trash2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { SimpleSelect } from "@/components/ui/simple-select";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Sheet,
  SheetBody,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { ListLoading } from "./list-loading";
import { Textarea } from "@/components/ui/textarea";
import {
  useCreateAdminTrack,
  useCreateAdminTrackPrize,
  useDeleteAdminTrack,
  useDeleteAdminTrackPrize,
  useUpdateAdminTrack,
  useUpdateAdminTrackPrize,
} from "@/hooks/mutations/use-admin-track-mutations";
import { useAdminSponsors } from "@/hooks/queries/use-admin-sponsors";
import { useTracks } from "@/hooks/queries/use-tracks";
import { nullableTrim } from "@/lib/url";

import type { SponsorDto } from "@/types/api/admin";
import type {
  TrackDto,
  TrackKind,
  TrackPrizeDto,
  TrackResourceDto,
} from "@/types/api/tracks";

function linesToList(raw: string): string[] {
  return raw
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
}

function sameStringList(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((item, i) => item === b[i]);
}

function sameResources(a: TrackResourceDto[], b: TrackResourceDto[]): boolean {
  return (
    a.length === b.length &&
    a.every((item, i) => item.label === b[i].label && item.url === b[i].url)
  );
}

function TrackModalForm({
  editing,
  sponsors,
  onClose,
  onBusyChange,
}: {
  editing: TrackDto | null;
  sponsors: SponsorDto[];
  onClose: () => void;
  onBusyChange: (busy: boolean) => void;
}) {
  const createMutation = useCreateAdminTrack();
  const updateMutation = useUpdateAdminTrack();

  const [name, setName] = useState(editing?.name ?? "");
  const [kind, setKind] = useState<TrackKind>(editing?.kind ?? "MAIN");
  const [sponsorId, setSponsorId] = useState(editing?.sponsor?.id ?? "");
  const [description, setDescription] = useState(editing?.description ?? "");
  const [qualificationText, setQualificationText] = useState(
    (editing?.qualificationRequirements ?? []).join("\n"),
  );
  const [extraPointsText, setExtraPointsText] = useState(
    (editing?.extraPoints ?? []).join("\n"),
  );
  const [resources, setResources] = useState<TrackResourceDto[]>(
    editing?.resources ?? [],
  );
  const [displayOrder, setDisplayOrder] = useState(
    String(editing?.displayOrder ?? 0),
  );

  const busy = createMutation.isPending || updateMutation.isPending;
  const activeError = createMutation.error ?? updateMutation.error;
  const parsedOrder = Number.parseInt(displayOrder, 10);
  const parsedQualifications = linesToList(qualificationText);
  const parsedExtraPoints = linesToList(extraPointsText);
  const cleanedResources = resources
    .map((item) => ({ label: item.label.trim(), url: item.url.trim() }))
    .filter((item) => item.label.length > 0 || item.url.length > 0);

  const isDirty = editing
    ? name.trim() !== editing.name ||
      kind !== editing.kind ||
      (kind === "SPONSOR" ? sponsorId : "") !== (editing.sponsor?.id ?? "") ||
      nullableTrim(description) !== editing.description ||
      !sameStringList(
        parsedQualifications,
        editing.qualificationRequirements,
      ) ||
      !sameStringList(parsedExtraPoints, editing.extraPoints) ||
      !sameResources(cleanedResources, editing.resources) ||
      (Number.isFinite(parsedOrder) ? parsedOrder : 0) !== editing.displayOrder
    : name.trim().length > 0;

  const canSubmit =
    name.trim().length > 0 &&
    (kind === "MAIN" || sponsorId.length > 0) &&
    (!editing || isDirty) &&
    !busy;

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!canSubmit) return;
    onBusyChange(true);
    try {
      if (editing) {
        await updateMutation.mutateAsync({
          trackId: editing.id,
          payload: {
            name: name.trim(),
            kind,
            sponsorId: kind === "SPONSOR" ? sponsorId : null,
            description: nullableTrim(description),
            qualificationRequirements: parsedQualifications,
            extraPoints: parsedExtraPoints,
            resources: cleanedResources,
            displayOrder: Number.isFinite(parsedOrder) ? parsedOrder : 0,
          },
        });
      } else {
        await createMutation.mutateAsync({
          name: name.trim(),
          kind,
          ...(kind === "SPONSOR" ? { sponsorId } : {}),
          ...(description.trim() ? { description: description.trim() } : {}),
          ...(parsedQualifications.length > 0
            ? { qualificationRequirements: parsedQualifications }
            : {}),
          ...(parsedExtraPoints.length > 0
            ? { extraPoints: parsedExtraPoints }
            : {}),
          ...(cleanedResources.length > 0
            ? { resources: cleanedResources }
            : {}),
          displayOrder: Number.isFinite(parsedOrder) ? parsedOrder : 0,
        });
      }
      onClose();
    } catch {
      // Kept open with inline error
    } finally {
      onBusyChange(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="flex min-h-0 flex-1 flex-col">
      <SheetHeader>
        <SheetTitle>{editing ? "Edit track" : "Add track"}</SheetTitle>
        <SheetDescription>
          {editing
            ? "Update track metadata. Tracks with submitted projects cannot change kind."
            : "Create a main or sponsor track for submissions and prizes."}
        </SheetDescription>
      </SheetHeader>

      <SheetBody className="space-y-4">

      <div className="space-y-2">
        <Label htmlFor="track-name">Track name</Label>
        <Input
          id="track-name"
          required
          maxLength={120}
          value={name}
          placeholder="Best DeFi Protocol"
          onChange={(e) => setName(e.target.value)}
        />
      </div>

      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor="track-kind">Kind</Label>
          <SimpleSelect
            id="track-kind"
            value={kind}
            onValueChange={(value) => setKind(value as TrackKind)}
            options={[
              { value: "MAIN", label: "Main track" },
              { value: "SPONSOR", label: "Sponsor track" },
            ]}
            className="w-full"
          />
        </div>

        <div className="space-y-2">
          <Label htmlFor="track-order">Display order</Label>
          <Input
            id="track-order"
            type="number"
            min={0}
            max={10000}
            value={displayOrder}
            onChange={(e) => setDisplayOrder(e.target.value)}
            className="font-mono tabular-nums"
          />
        </div>
      </div>

      {kind === "SPONSOR" && (
        <div className="space-y-2">
          <Label htmlFor="track-sponsor">Sponsor organization</Label>
          <SimpleSelect
            id="track-sponsor"
            required
            value={sponsorId}
            placeholder="Select sponsor"
            onValueChange={setSponsorId}
            options={sponsors.map((s) => ({ value: s.id, label: s.name }))}
            className="w-full"
          />
          {sponsors.length === 0 && (
            <p className="text-xs text-warning">
              Create a sponsor organization first on the Sponsors page.
            </p>
          )}
        </div>
      )}

      <div className="space-y-2">
        <Label htmlFor="track-desc">
          Description{" "}
          <span className="font-normal text-muted-foreground">
            (optional, Markdown supported)
          </span>
        </Label>
        <Textarea
          id="track-desc"
          rows={5}
          maxLength={10000}
          value={description}
          placeholder="Challenge overview and ideas to get builders started"
          onChange={(e) => setDescription(e.target.value)}
        />
      </div>

      <div className="space-y-2">
        <Label htmlFor="track-qualifications">
          Qualification requirements{" "}
          <span className="font-normal text-muted-foreground">
            (optional, one per line, max 20)
          </span>
        </Label>
        <Textarea
          id="track-qualifications"
          rows={4}
          value={qualificationText}
          placeholder="One requirement per line"
          onChange={(e) => setQualificationText(e.target.value)}
        />
      </div>

      <div className="space-y-2">
        <Label htmlFor="track-extra-points">
          Extra points{" "}
          <span className="font-normal text-muted-foreground">
            (optional, one per line, max 20)
          </span>
        </Label>
        <Textarea
          id="track-extra-points"
          rows={3}
          value={extraPointsText}
          placeholder="Bonus criteria, one per line"
          onChange={(e) => setExtraPointsText(e.target.value)}
        />
      </div>

      <div className="space-y-2.5">
        <div className="flex items-center justify-between gap-2">
          <Label>
            Links &amp; resources{" "}
            <span className="font-normal text-muted-foreground">
              (optional, https://, max 20)
            </span>
          </Label>
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={busy || resources.length >= 20}
            onClick={() =>
              setResources((prev) => [...prev, { label: "", url: "" }])
            }
          >
            <Plus className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
            <span>Add link</span>
          </Button>
        </div>
        {resources.length > 0 && (
          <div className="space-y-2">
            {resources.map((item, idx) => (
              <div
                key={idx}
                className="grid gap-2 sm:grid-cols-[1fr_1.4fr_auto] sm:items-center"
              >
                <Input
                  maxLength={120}
                  value={item.label}
                  aria-label={`Resource ${idx + 1} label`}
                  placeholder="Docs / Discord"
                  onChange={(e) =>
                    setResources((prev) =>
                      prev.map((row, i) =>
                        i === idx ? { ...row, label: e.target.value } : row,
                      ),
                    )
                  }
                />
                <Input
                  type="url"
                  maxLength={2048}
                  value={item.url}
                  aria-label={`Resource ${idx + 1} URL`}
                  placeholder="https://..."
                  onChange={(e) =>
                    setResources((prev) =>
                      prev.map((row, i) =>
                        i === idx ? { ...row, url: e.target.value } : row,
                      ),
                    )
                  }
                />
                <Button
                  type="button"
                  variant="ghost"
                  size="icon"
                  aria-label={`Remove resource ${idx + 1}`}
                  onClick={() =>
                    setResources((prev) => prev.filter((_, i) => i !== idx))
                  }
                  className="text-muted-foreground hover:text-destructive"
                >
                  <Trash2
                    className="size-4"
                    strokeWidth={1.5}
                    aria-hidden="true"
                  />
                </Button>
              </div>
            ))}
          </div>
        )}
      </div>

      {activeError && (
        <Alert variant="destructive">
          <AlertDescription className="space-y-1 text-xs">
            <p>{activeError.message}</p>
            {activeError.fields.length > 0 && (
              <ul className="list-disc space-y-0.5 pl-4">
                {activeError.fields.map((f, i) => (
                  <li key={`${f.path}-${i}`}>
                    {f.path}: {f.message}
                  </li>
                ))}
              </ul>
            )}
          </AlertDescription>
        </Alert>
      )}
      </SheetBody>

      <SheetFooter>
        <Button type="button" variant="ghost" disabled={busy} onClick={onClose}>
          Cancel
        </Button>
        <Button type="submit" disabled={!canSubmit} aria-busy={busy}>
          {busy && (
            <Loader2
              className="size-4 animate-spin"
              strokeWidth={1.5}
              aria-hidden="true"
            />
          )}
          <span>{editing ? "Save track" : "Create track"}</span>
        </Button>
      </SheetFooter>
    </form>
  );
}

function PrizeModalForm({
  trackId,
  trackName,
  editing,
  onClose,
  onBusyChange,
}: {
  trackId: string;
  trackName: string;
  editing: TrackPrizeDto | null;
  onClose: () => void;
  onBusyChange: (busy: boolean) => void;
}) {
  const createMutation = useCreateAdminTrackPrize();
  const updateMutation = useUpdateAdminTrackPrize();

  const [prizeName, setPrizeName] = useState(editing?.prizeName ?? "");
  const [prize, setPrize] = useState(editing?.prize ?? "");
  const [description, setDescription] = useState(editing?.description ?? "");
  const [displayOrder, setDisplayOrder] = useState(
    String(editing?.displayOrder ?? 0),
  );

  const busy = createMutation.isPending || updateMutation.isPending;
  const activeError = createMutation.error ?? updateMutation.error;
  const parsedOrder = Number.parseInt(displayOrder, 10);

  const isDirty = editing
    ? prizeName.trim() !== editing.prizeName ||
      prize.trim() !== editing.prize ||
      nullableTrim(description) !== editing.description ||
      (Number.isFinite(parsedOrder) ? parsedOrder : 0) !== editing.displayOrder
    : prizeName.trim().length > 0 && prize.trim().length > 0;

  const canSubmit =
    prizeName.trim().length > 0 &&
    prize.trim().length > 0 &&
    (!editing || isDirty) &&
    !busy;

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!canSubmit) return;
    onBusyChange(true);
    try {
      if (editing) {
        await updateMutation.mutateAsync({
          trackId,
          prizeId: editing.id,
          payload: {
            prizeName: prizeName.trim(),
            prize: prize.trim(),
            description: nullableTrim(description),
            displayOrder: Number.isFinite(parsedOrder) ? parsedOrder : 0,
          },
        });
      } else {
        await createMutation.mutateAsync({
          trackId,
          payload: {
            prizeName: prizeName.trim(),
            prize: prize.trim(),
            ...(description.trim() ? { description: description.trim() } : {}),
            displayOrder: Number.isFinite(parsedOrder) ? parsedOrder : 0,
          },
        });
      }
      onClose();
    } catch {
      // Kept open with inline error
    } finally {
      onBusyChange(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="flex min-h-0 flex-1 flex-col">
      <SheetHeader>
        <SheetTitle>{editing ? "Edit prize" : "Add prize"}</SheetTitle>
        <SheetDescription>
          {editing
            ? `Update prize under ${trackName}.`
            : `Add a prize tier under ${trackName}.`}
        </SheetDescription>
      </SheetHeader>

      <SheetBody className="space-y-4">

      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor="prize-label">Prize label</Label>
          <Input
            id="prize-label"
            required
            maxLength={120}
            value={prizeName}
            placeholder="1st Place"
            onChange={(e) => setPrizeName(e.target.value)}
          />
        </div>
        <div className="space-y-2">
          <Label htmlFor="prize-reward">Reward</Label>
          <Input
            id="prize-reward"
            required
            maxLength={200}
            value={prize}
            placeholder="$5,000"
            onChange={(e) => setPrize(e.target.value)}
          />
        </div>
      </div>

      <div className="space-y-2">
        <Label htmlFor="prize-order">Display order</Label>
        <Input
          id="prize-order"
          type="number"
          min={0}
          max={10000}
          value={displayOrder}
          onChange={(e) => setDisplayOrder(e.target.value)}
          className="max-w-32 font-mono tabular-nums"
        />
      </div>

      <div className="space-y-2">
        <Label htmlFor="prize-desc">
          Notes{" "}
          <span className="font-normal text-muted-foreground">(optional)</span>
        </Label>
        <Textarea
          id="prize-desc"
          rows={2}
          maxLength={1000}
          value={description}
          onChange={(e) => setDescription(e.target.value)}
        />
      </div>

      {activeError && (
        <Alert variant="destructive">
          <AlertDescription className="space-y-1 text-xs">
            <p>{activeError.message}</p>
            {activeError.fields.length > 0 && (
              <ul className="list-disc space-y-0.5 pl-4">
                {activeError.fields.map((f, i) => (
                  <li key={`${f.path}-${i}`}>
                    {f.path}: {f.message}
                  </li>
                ))}
              </ul>
            )}
          </AlertDescription>
        </Alert>
      )}
      </SheetBody>

      <SheetFooter>
        <Button type="button" variant="ghost" disabled={busy} onClick={onClose}>
          Cancel
        </Button>
        <Button type="submit" disabled={!canSubmit} aria-busy={busy}>
          {busy && (
            <Loader2
              className="size-4 animate-spin"
              strokeWidth={1.5}
              aria-hidden="true"
            />
          )}
          <span>{editing ? "Save prize" : "Create prize"}</span>
        </Button>
      </SheetFooter>
    </form>
  );
}

export function AdminTracksView() {
  const [kindFilter, setKindFilter] = useState<TrackKind | "ALL">("ALL");
  const tracksQuery = useTracks(kindFilter === "ALL" ? undefined : kindFilter);
  const sponsorsQuery = useAdminSponsors({ limit: 100 });
  const deleteTrack = useDeleteAdminTrack();
  const deletePrize = useDeleteAdminTrackPrize();

  const [trackModal, setTrackModal] = useState<{
    open: boolean;
    editing: TrackDto | null;
  }>({ open: false, editing: null });
  const [prizeModal, setPrizeModal] = useState<{
    open: boolean;
    trackId: string;
    trackName: string;
    editing: TrackPrizeDto | null;
  } | null>(null);
  const [modalBusy, setModalBusy] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState<
    | { type: "track"; track: TrackDto }
    | { type: "prize"; trackId: string; prize: TrackPrizeDto }
    | null
  >(null);

  const deleteBusy = deleteTrack.isPending || deletePrize.isPending;
  const deleteError = deleteTrack.error ?? deletePrize.error;

  const runDelete = async () => {
    if (!confirmDelete) return;
    try {
      if (confirmDelete.type === "track") {
        await deleteTrack.mutateAsync(confirmDelete.track.id);
      } else {
        await deletePrize.mutateAsync({
          trackId: confirmDelete.trackId,
          prizeId: confirmDelete.prize.id,
        });
      }
      setConfirmDelete(null);
    } catch {
      // Keep open with inline error
    }
  };

  return (
    <div>
      <PageHeader
        index="05"
        title="Tracks & prizes"
        description="Manage main tracks, sponsor bounties, and prize tiers"
        actions={
          <Button
            type="button"
            onClick={() => setTrackModal({ open: true, editing: null })}
          >
            <Plus className="size-4" strokeWidth={1.5} aria-hidden="true" />
            <span>Add track</span>
          </Button>
        }
      />

      <main className="w-full space-y-6 px-6 py-8 sm:px-8">
        <div
          className="flex flex-wrap items-center gap-1.5"
          role="group"
          aria-label="Filter tracks by kind"
        >
          {(["ALL", "MAIN", "SPONSOR"] as const).map((tab) => {
            const active = kindFilter === tab;
            return (
              <Button
                size="sm"
                variant={active ? "secondary" : "ghost"}
                key={tab}
                type="button"
                aria-pressed={active}
                onClick={() => setKindFilter(tab)}
                className={active ? "text-primary" : "text-muted-foreground"}
              >
                {tab === "ALL" ? "All" : tab === "MAIN" ? "Main" : "Sponsor"}
              </Button>
            );
          })}
        </div>

        {(tracksQuery.isPending || tracksQuery.isPlaceholderData) && (
          <ListLoading label="Loading tracks" compact />
        )}
        {!tracksQuery.isPending && tracksQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {tracksQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={tracksQuery.isFetching}
              aria-busy={tracksQuery.isFetching}
              onClick={() => void tracksQuery.refetch()}
            >
              {tracksQuery.isFetching && (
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

        {tracksQuery.data && !tracksQuery.isPlaceholderData && (
          <>
            {tracksQuery.data.items.length === 0 ? (
              <div className="border-t border-border py-12 text-center text-sm text-muted-foreground">
                No tracks found
              </div>
            ) : (
              <div className="divide-y divide-border border-y border-border">
                {tracksQuery.data.items.map((track) => (
                  <section
                    key={track.id}
                    className="staff-track space-y-5 py-7"
                  >
                    <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                      <div className="min-w-0 space-y-1">
                        <div className="flex flex-wrap items-center gap-2.5">
                          <h2 className="text-base font-medium text-foreground">
                            {track.name}
                          </h2>
                          <span className="text-sm text-muted-foreground">
                            {track.kind === "MAIN" ? "Main" : "Sponsor"}
                          </span>
                          {track.sponsor && (
                            <span className="text-sm text-primary">
                              {track.sponsor.name}
                            </span>
                          )}
                          <span className="text-sm text-muted-foreground tabular-nums">
                            Order {track.displayOrder}
                          </span>
                        </div>
                        {track.description && (
                          <p className="line-clamp-2 text-sm text-muted-foreground">
                            {track.description}
                          </p>
                        )}
                        {(track.qualificationRequirements.length > 0 ||
                          track.extraPoints.length > 0 ||
                          track.resources.length > 0) && (
                          <p className="text-xs text-muted-foreground tabular-nums">
                            {[
                              track.qualificationRequirements.length > 0
                                ? `${track.qualificationRequirements.length} requirements`
                                : null,
                              track.extraPoints.length > 0
                                ? `${track.extraPoints.length} extra points`
                                : null,
                              track.resources.length > 0
                                ? `${track.resources.length} links`
                                : null,
                            ]
                              .filter(Boolean)
                              .join(" · ")}
                          </p>
                        )}
                      </div>

                      <div className="flex flex-wrap items-center gap-2">
                        <Button
                          type="button"
                          variant="outline"
                          size="sm"
                          onClick={() =>
                            setPrizeModal({
                              open: true,
                              trackId: track.id,
                              trackName: track.name,
                              editing: null,
                            })
                          }
                        >
                          <Plus
                            className="size-3.5"
                            strokeWidth={1.5}
                            aria-hidden="true"
                          />
                          <span>Add prize</span>
                        </Button>
                        <Button
                          type="button"
                          variant="outline"
                          size="sm"
                          onClick={() =>
                            setTrackModal({ open: true, editing: track })
                          }
                        >
                          Edit
                        </Button>
                        <Button
                          type="button"
                          variant="ghost"
                          size="sm"
                          onClick={() => {
                            deleteTrack.reset();
                            setConfirmDelete({ type: "track", track });
                          }}
                          className="text-muted-foreground hover:text-destructive"
                        >
                          <Trash2
                            className="size-4"
                            strokeWidth={1.5}
                            aria-hidden="true"
                          />
                          <span>Delete</span>
                        </Button>
                      </div>
                    </div>

                    {track.prizes.length > 0 && (
                      <div className="space-y-1 pl-0 sm:pl-5">
                        {track.prizes.map((prize) => (
                          <div
                            key={prize.id}
                            className="flex flex-col gap-2 border-b border-border/60 py-2.5 last:border-b-0 sm:flex-row sm:items-center sm:justify-between"
                          >
                            <div className="min-w-0">
                              <div className="flex flex-wrap items-center gap-3 text-sm">
                                <span className="font-medium text-foreground">
                                  {prize.prizeName}
                                </span>
                                <span className="font-mono text-sm text-primary tabular-nums">
                                  {prize.prize}
                                </span>
                              </div>
                              {prize.description && (
                                <p className="text-xs text-muted-foreground">
                                  {prize.description}
                                </p>
                              )}
                            </div>

                            <div className="flex shrink-0 items-center gap-1.5">
                              <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                onClick={() =>
                                  setPrizeModal({
                                    open: true,
                                    trackId: track.id,
                                    trackName: track.name,
                                    editing: prize,
                                  })
                                }
                              >
                                Edit
                              </Button>
                              <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                onClick={() => {
                                  deletePrize.reset();
                                  setConfirmDelete({
                                    type: "prize",
                                    trackId: track.id,
                                    prize,
                                  });
                                }}
                                className="text-muted-foreground hover:text-destructive"
                              >
                                Delete
                              </Button>
                            </div>
                          </div>
                        ))}
                      </div>
                    )}
                  </section>
                ))}
              </div>
            )}
          </>
        )}
      </main>

      <Sheet
        open={trackModal.open}
        onOpenChange={(open) => {
          if (!open && !modalBusy)
            setTrackModal({ open: false, editing: null });
        }}
      >
        <SheetContent className="sm:max-w-2xl">
          <TrackModalForm
            key={trackModal.editing?.id ?? "new-track"}
            editing={trackModal.editing}
            sponsors={sponsorsQuery.data?.items ?? []}
            onClose={() => setTrackModal({ open: false, editing: null })}
            onBusyChange={setModalBusy}
          />
        </SheetContent>
      </Sheet>

      <Sheet
        open={prizeModal !== null}
        onOpenChange={(open) => {
          if (!open && !modalBusy) setPrizeModal(null);
        }}
      >
        <SheetContent className="sm:max-w-lg">
          {prizeModal && (
            <PrizeModalForm
              key={prizeModal.editing?.id ?? `${prizeModal.trackId}-new-prize`}
              trackId={prizeModal.trackId}
              trackName={prizeModal.trackName}
              editing={prizeModal.editing}
              onClose={() => setPrizeModal(null)}
              onBusyChange={setModalBusy}
            />
          )}
        </SheetContent>
      </Sheet>

      <Dialog
        open={confirmDelete !== null}
        onOpenChange={(open) => {
          if (!open && !deleteBusy) setConfirmDelete(null);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {confirmDelete?.type === "track"
                ? "Delete track?"
                : "Delete prize?"}
            </DialogTitle>
            <DialogDescription>
              {confirmDelete?.type === "track"
                ? `Delete "${confirmDelete.track.name}" and all prizes underneath it? Tracks referenced by submitted projects cannot be deleted.`
                : `Delete "${confirmDelete?.prize.prizeName ?? ""}"?`}
            </DialogDescription>
          </DialogHeader>
          {deleteError && (
            <p role="alert" className="text-xs text-destructive">
              {deleteError.message}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={deleteBusy}
              onClick={() => setConfirmDelete(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              disabled={deleteBusy}
              aria-busy={deleteBusy}
              onClick={() => void runDelete()}
            >
              {deleteBusy && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Delete</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

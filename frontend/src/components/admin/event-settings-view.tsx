"use client";

import { useState, type FormEvent } from "react";
import { Check, Loader2 } from "lucide-react";

import {
  fromDatetimeLocalValue,
  toDatetimeLocalValue,
} from "@/components/admin/form-styles";
import { PageHeader } from "@/components/layout/page-header";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { DateTimePicker } from "@/components/ui/date-time-picker";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { Textarea } from "@/components/ui/textarea";
import { useUpdateAdminEvent } from "@/hooks/mutations/use-admin-event-mutations";
import { useEvent } from "@/hooks/queries/use-event";
import type { EventSettingsDto } from "@/types/api/event";

interface EventFormState {
  name: string;
  timezone: string;
  rulesVersion: string;
  rulesMarkdown: string;
  startAt: string;
  endAt: string;
  showcaseReleaseAt: string;
  minTeamSize: string;
  maxTeamSize: string;
}

function initialEventForm(event: EventSettingsDto | null): EventFormState {
  if (!event) {
    return {
      name: "Defy '27",
      timezone: "Asia/Kolkata",
      rulesVersion: "1.0",
      rulesMarkdown: "",
      startAt: "",
      endAt: "",
      showcaseReleaseAt: "",
      minTeamSize: "4",
      maxTeamSize: "6",
    };
  }
  return {
    name: event.name,
    timezone: event.timezone,
    rulesVersion: event.rulesVersion,
    rulesMarkdown: event.rulesMarkdown,
    startAt: toDatetimeLocalValue(event.startAt),
    endAt: toDatetimeLocalValue(event.endAt),
    showcaseReleaseAt: toDatetimeLocalValue(event.showcaseReleaseAt),
    minTeamSize: String(event.minTeamSize),
    maxTeamSize: String(event.maxTeamSize),
  };
}

function EventSettingsForm({ event }: { event: EventSettingsDto | null }) {
  const updateMutation = useUpdateAdminEvent();
  const base = initialEventForm(event);
  const [formOverride, setFormOverride] = useState<EventFormState | null>(null);
  const [savedNotice, setSavedNotice] = useState(false);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [switchAction, setSwitchAction] = useState<{
    field: "submissionsOpen" | "showcaseOpen";
    next: boolean;
  } | null>(null);

  const form = formOverride ?? base;
  const isDirty =
    event === null
      ? Boolean(form.startAt && form.endAt && form.showcaseReleaseAt)
      : JSON.stringify(form) !== JSON.stringify(base);

  const patch = (next: Partial<EventFormState>) => {
    setSavedNotice(false);
    setFormOverride({ ...(formOverride ?? base), ...next });
  };

  const fieldError = (path: string) =>
    updateMutation.error?.fields.find((f) => f.path === path)?.message;

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    if (!isDirty) return;
    updateMutation.reset();
    setSavedNotice(false);
    setConfirmOpen(true);
  };

  const confirmSave = async () => {
    const startIso = fromDatetimeLocalValue(form.startAt);
    const endIso = fromDatetimeLocalValue(form.endAt);
    const showcaseIso = fromDatetimeLocalValue(form.showcaseReleaseAt);
    const minSize = Number.parseInt(form.minTeamSize, 10);
    const maxSize = Number.parseInt(form.maxTeamSize, 10);

    // Send only changed fields when updating so unchanged timestamps keep full sub-minute precision.
    const payload =
      event === null
        ? {
            name: form.name.trim(),
            timezone: form.timezone.trim(),
            rulesVersion: form.rulesVersion.trim(),
            rulesMarkdown: form.rulesMarkdown,
            ...(startIso ? { startAt: startIso } : {}),
            ...(endIso ? { endAt: endIso } : {}),
            ...(showcaseIso ? { showcaseReleaseAt: showcaseIso } : {}),
            ...(Number.isFinite(minSize) ? { minTeamSize: minSize } : {}),
            ...(Number.isFinite(maxSize) ? { maxTeamSize: maxSize } : {}),
          }
        : {
            ...(form.name.trim() !== base.name
              ? { name: form.name.trim() }
              : {}),
            ...(form.timezone.trim() !== base.timezone
              ? { timezone: form.timezone.trim() }
              : {}),
            ...(form.rulesVersion.trim() !== base.rulesVersion
              ? { rulesVersion: form.rulesVersion.trim() }
              : {}),
            ...(form.rulesMarkdown !== base.rulesMarkdown
              ? { rulesMarkdown: form.rulesMarkdown }
              : {}),
            ...(form.startAt !== base.startAt && startIso
              ? { startAt: startIso }
              : {}),
            ...(form.endAt !== base.endAt && endIso ? { endAt: endIso } : {}),
            ...(form.showcaseReleaseAt !== base.showcaseReleaseAt && showcaseIso
              ? { showcaseReleaseAt: showcaseIso }
              : {}),
            ...(form.minTeamSize !== base.minTeamSize &&
            Number.isFinite(minSize)
              ? { minTeamSize: minSize }
              : {}),
            ...(form.maxTeamSize !== base.maxTeamSize &&
            Number.isFinite(maxSize)
              ? { maxTeamSize: maxSize }
              : {}),
          };

    try {
      await updateMutation.mutateAsync(payload);
      setFormOverride(null);
      setSavedNotice(true);
      setConfirmOpen(false);
    } catch {
      // Keep dialog open with inline error message
    }
  };

  const confirmSwitch = async () => {
    if (!switchAction) return;
    try {
      await updateMutation.mutateAsync({
        [switchAction.field]: switchAction.next,
      });
      setSwitchAction(null);
      setSavedNotice(true);
    } catch {
      // Displayed inside the dialog
    }
  };

  return (
    <form onSubmit={handleSubmit} className="staff-settings space-y-10">
      {event && (
        <section className="space-y-4">
          <div>
            <h2>Manual controls</h2>
            <p className="text-xs text-muted-foreground">
              Timers are shown to users for guidance. These switches control
              actual API access immediately.
            </p>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="flex items-center justify-between gap-4 rounded-xl border border-border bg-card/50 p-4">
              <div className="space-y-1">
                <div className="flex items-center gap-2">
                  <p className="text-sm font-medium text-foreground">
                    Submissions
                  </p>
                  <Badge
                    variant={event.submissionsOpen ? "default" : "destructive"}
                  >
                    {event.submissionsOpen ? "Open" : "Closed"}
                  </Badge>
                </div>
                <p className="text-xs text-muted-foreground">
                  {event.submissionsOpen
                    ? "Teams can create, edit, and submit."
                    : "All team and submission writes are locked."}
                </p>
              </div>
              <Button
                type="button"
                variant={event.submissionsOpen ? "destructive" : "default"}
                size="sm"
                disabled={updateMutation.isPending}
                onClick={() => {
                  updateMutation.reset();
                  setSwitchAction({
                    field: "submissionsOpen",
                    next: !event.submissionsOpen,
                  });
                }}
              >
                {event.submissionsOpen ? "Close" : "Open"}
              </Button>
            </div>

            <div className="flex items-center justify-between gap-4 rounded-xl border border-border bg-card/50 p-4">
              <div className="space-y-1">
                <div className="flex items-center gap-2">
                  <p className="text-sm font-medium text-foreground">
                    Public showcase
                  </p>
                  <Badge variant={event.showcaseOpen ? "default" : "secondary"}>
                    {event.showcaseOpen ? "Live" : "Hidden"}
                  </Badge>
                </div>
                <p className="text-xs text-muted-foreground">
                  {event.showcaseOpen
                    ? "Submitted projects are publicly visible."
                    : "Visitors see the countdown or opening soon screen."}
                </p>
              </div>
              <Button
                type="button"
                variant={event.showcaseOpen ? "destructive" : "default"}
                size="sm"
                disabled={updateMutation.isPending}
                onClick={() => {
                  updateMutation.reset();
                  setSwitchAction({
                    field: "showcaseOpen",
                    next: !event.showcaseOpen,
                  });
                }}
              >
                {event.showcaseOpen ? "Hide" : "Open"}
              </Button>
            </div>
          </div>
        </section>
      )}

      {!event && (
        <div className="border-b border-warning/60 pb-4 text-sm text-warning">
          No event window is configured yet. Set start, deadline, and showcase
          release dates to open submissions.
        </div>
      )}

      <section>
        <h2>Event details</h2>
        <div className="staff-fields">
          <div className="space-y-2 sm:col-span-1">
            <Label htmlFor="event-name">Event name</Label>
            <Input
              id="event-name"
              required
              maxLength={120}
              value={form.name}
              aria-invalid={Boolean(fieldError("name"))}
              onChange={(e) => patch({ name: e.target.value })}
            />
            {fieldError("name") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("name")}
              </p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="event-timezone">Timezone</Label>
            <Input
              id="event-timezone"
              required
              maxLength={64}
              value={form.timezone}
              placeholder="Asia/Kolkata"
              aria-invalid={Boolean(fieldError("timezone"))}
              onChange={(e) => patch({ timezone: e.target.value })}
            />
            {fieldError("timezone") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("timezone")}
              </p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="event-rules-version">Rules version</Label>
            <Input
              id="event-rules-version"
              required
              maxLength={40}
              value={form.rulesVersion}
              placeholder="1.0"
              aria-invalid={Boolean(fieldError("rulesVersion"))}
              onChange={(e) => patch({ rulesVersion: e.target.value })}
            />
            {fieldError("rulesVersion") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("rulesVersion")}
              </p>
            )}
          </div>
        </div>
      </section>

      <section className="space-y-4 border-t border-border pt-6">
        <div>
          <h2 className="text-sm font-medium text-foreground">
            Submission schedule
          </h2>
          <p className="text-xs text-muted-foreground">
            Enter times in your local time zone.
          </p>
        </div>

        <div className="staff-fields">
          <div className="space-y-2">
            <Label htmlFor="event-start-at">Submissions open</Label>
            <DateTimePicker
              id="event-start-at"
              required
              value={form.startAt}
              ariaInvalid={Boolean(fieldError("startAt"))}
              onChange={(next) => patch({ startAt: next })}
            />
            {fieldError("startAt") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("startAt")}
              </p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="event-end-at">Submission deadline</Label>
            <DateTimePicker
              id="event-end-at"
              required
              value={form.endAt}
              ariaInvalid={Boolean(fieldError("endAt"))}
              onChange={(next) => patch({ endAt: next })}
            />
            {fieldError("endAt") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("endAt")}
              </p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="event-showcase-at">Showcase release</Label>
            <DateTimePicker
              id="event-showcase-at"
              required
              value={form.showcaseReleaseAt}
              ariaInvalid={Boolean(fieldError("showcaseReleaseAt"))}
              onChange={(next) => patch({ showcaseReleaseAt: next })}
            />
            <p className="text-xs text-muted-foreground">
              Must be at or after the deadline
            </p>
            {fieldError("showcaseReleaseAt") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("showcaseReleaseAt")}
              </p>
            )}
          </div>
        </div>
      </section>

      <section className="space-y-4 border-t border-border pt-6">
        <h2 className="text-sm font-medium text-foreground">Team size</h2>
        <div className="grid max-w-md gap-6 sm:grid-cols-2">
          <div className="space-y-2">
            <Label htmlFor="event-min-size">Minimum members</Label>
            <Input
              id="event-min-size"
              type="number"
              min={1}
              max={20}
              required
              value={form.minTeamSize}
              aria-invalid={Boolean(fieldError("minTeamSize"))}
              onChange={(e) => patch({ minTeamSize: e.target.value })}
              className="font-mono tabular-nums"
            />
            {fieldError("minTeamSize") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("minTeamSize")}
              </p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="event-max-size">Maximum members</Label>
            <Input
              id="event-max-size"
              type="number"
              min={1}
              max={20}
              required
              value={form.maxTeamSize}
              aria-invalid={Boolean(fieldError("maxTeamSize"))}
              onChange={(e) => patch({ maxTeamSize: e.target.value })}
              className="font-mono tabular-nums"
            />
            {fieldError("maxTeamSize") && (
              <p role="alert" className="text-xs text-destructive">
                {fieldError("maxTeamSize")}
              </p>
            )}
          </div>
        </div>
      </section>

      <section className="space-y-2 border-t border-border pt-6">
        <div>
          <h2>
            <Label htmlFor="event-rules-md" className="text-[inherit]">
              Event rules
            </Label>
          </h2>
          <span className="font-mono text-xs text-muted-foreground tabular-nums">
            {form.rulesMarkdown.length}/50000
          </span>
        </div>
        <div>
          <Textarea
            id="event-rules-md"
            rows={8}
            maxLength={50000}
            value={form.rulesMarkdown}
            aria-invalid={Boolean(fieldError("rulesMarkdown"))}
            placeholder="Outline eligibility, judging criteria, and submission requirements"
            onChange={(e) => patch({ rulesMarkdown: e.target.value })}
          />
          {fieldError("rulesMarkdown") && (
            <p role="alert" className="text-xs text-destructive">
              {fieldError("rulesMarkdown")}
            </p>
          )}
        </div>
      </section>

      {updateMutation.error && !confirmOpen && (
        <p role="alert" className="text-sm text-destructive">
          {updateMutation.error.message}
        </p>
      )}

      <div className="flex flex-wrap items-center gap-3 border-t border-border pt-6">
        <Button
          type="submit"
          disabled={!isDirty || updateMutation.isPending}
          aria-busy={updateMutation.isPending}
        >
          {updateMutation.isPending && (
            <Loader2
              className="size-4 animate-spin"
              strokeWidth={1.5}
              aria-hidden="true"
            />
          )}
          <span>Save event settings</span>
        </Button>

        {savedNotice && (
          <span className="inline-flex items-center gap-1.5 text-xs text-primary">
            <Check className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
            <span>Saved</span>
          </span>
        )}
      </div>

      <Dialog
        open={confirmOpen}
        onOpenChange={(open) => {
          if (!open && !updateMutation.isPending) setConfirmOpen(false);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Save event settings?</DialogTitle>
            <DialogDescription>
              Schedule and team-size changes apply immediately to all
              participants and submissions.
            </DialogDescription>
          </DialogHeader>
          {updateMutation.error && (
            <div role="alert" className="space-y-1 text-xs text-destructive">
              <p>{updateMutation.error.message}</p>
              {updateMutation.error.fields.length > 0 && (
                <ul className="list-disc space-y-0.5 pl-4">
                  {updateMutation.error.fields.map((f, i) => (
                    <li key={`${f.path}-${i}`}>
                      {f.path}: {f.message}
                    </li>
                  ))}
                </ul>
              )}
            </div>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={updateMutation.isPending}
              onClick={() => setConfirmOpen(false)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              disabled={updateMutation.isPending}
              aria-busy={updateMutation.isPending}
              onClick={() => void confirmSave()}
            >
              {updateMutation.isPending && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Confirm</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog
        open={switchAction !== null}
        onOpenChange={(open) => {
          if (!open && !updateMutation.isPending) setSwitchAction(null);
        }}
      >
        <DialogContent className="sm:max-w-md">
          <DialogHeader>
            <DialogTitle>
              {switchAction?.field === "submissionsOpen"
                ? switchAction.next
                  ? "Open submissions?"
                  : "Close submissions?"
                : switchAction?.next
                  ? "Open public showcase?"
                  : "Hide public showcase?"}
            </DialogTitle>
            <DialogDescription>
              {switchAction?.field === "submissionsOpen"
                ? switchAction.next
                  ? "Teams will immediately be able to create, edit, and submit projects."
                  : "All participant team and project edits will immediately be blocked."
                : switchAction?.next
                  ? "All submitted projects will immediately become publicly visible."
                  : "Visitors will immediately see the countdown or opening soon screen."}
            </DialogDescription>
          </DialogHeader>
          {updateMutation.error && (
            <p role="alert" className="text-xs text-destructive">
              {updateMutation.error.message}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={updateMutation.isPending}
              onClick={() => setSwitchAction(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant={switchAction?.next ? "default" : "destructive"}
              disabled={updateMutation.isPending}
              aria-busy={updateMutation.isPending}
              onClick={() => void confirmSwitch()}
            >
              {updateMutation.isPending && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Confirm</span>
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </form>
  );
}

export function AdminEventSettingsView() {
  const eventQuery = useEvent();

  return (
    <div>
      <PageHeader
        index="02"
        title="Event settings"
        description="Set the submission window, team requirements, and showcase date."
      />

      <main className="w-full px-6 py-8 sm:px-8">
        {eventQuery.isPending && (
          <div
            className="space-y-6"
            aria-busy="true"
            aria-label="Loading event settings"
          >
            <Skeleton className="h-12 w-full rounded-sm bg-card" />
            <Skeleton className="h-24 w-full rounded-sm bg-card" />
            <Skeleton className="h-48 w-full rounded-sm bg-card" />
          </div>
        )}

        {!eventQuery.isPending && eventQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {eventQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={eventQuery.isFetching}
              aria-busy={eventQuery.isFetching}
              onClick={() => void eventQuery.refetch()}
            >
              {eventQuery.isFetching && (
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

        {!eventQuery.isPending && !eventQuery.error && (
          <EventSettingsForm
            key={eventQuery.data?.updatedAt ?? "new-event"}
            event={eventQuery.data ?? null}
          />
        )}
      </main>
    </div>
  );
}

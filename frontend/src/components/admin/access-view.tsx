"use client";

import { useMemo, useState, type FormEvent } from "react";
import { Ellipsis, Loader2, Plus, Search, Upload } from "lucide-react";

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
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
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { ListLoading } from "./list-loading";
import { Textarea } from "@/components/ui/textarea";
import {
  useCreateAdminAccess,
  useDisableAdminUser,
  useEnableAdminUser,
  useImportAdminAccess,
  useRestoreAdminAccess,
  useRevokeAdminAccess,
  useUpdateAdminAccessEmail,
  useUpdateAdminAccessRole,
} from "@/hooks/mutations/use-admin-access-mutations";
import { useAdminAccess } from "@/hooks/queries/use-admin-access";
import { useAdminSponsors } from "@/hooks/queries/use-admin-sponsors";
import type {
  AccessEntryDto,
  AccessStatusFilter,
  ImportAccessResponse,
  SponsorDto,
} from "@/types/api/admin";
import { roleLabel, type PlatformRole } from "@/types/api/common";

type AssignableRole = "PARTICIPANT" | "SPONSOR" | "OC";

type RowAction =
  | { kind: "email"; entry: AccessEntryDto }
  | { kind: "role"; entry: AccessEntryDto }
  | { kind: "revoke"; entry: AccessEntryDto }
  | { kind: "restore"; entry: AccessEntryDto }
  | { kind: "disable"; entry: AccessEntryDto }
  | { kind: "enable"; entry: AccessEntryDto }
  | null;

function parseBulkEmails(raw: string): string[] {
  return raw
    .split(/[\n,;]+/)
    .map((s) => s.trim())
    .filter(Boolean);
}

function AddAccessForm({
  sponsors,
  onClose,
  onBusyChange,
  canAssignOc,
}: {
  sponsors: SponsorDto[];
  onClose: () => void;
  onBusyChange: (busy: boolean) => void;
  canAssignOc: boolean;
}) {
  const createMutation = useCreateAdminAccess();
  const [email, setEmail] = useState("");
  const [role, setRole] = useState<AssignableRole>("PARTICIPANT");
  const [sponsorId, setSponsorId] = useState("");

  const canSubmit =
    email.trim().length > 0 &&
    (role !== "SPONSOR" || sponsorId.length > 0) &&
    !createMutation.isPending;

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!canSubmit) return;
    onBusyChange(true);
    try {
      await createMutation.mutateAsync({
        email: email.trim(),
        role,
        ...(role === "SPONSOR" ? { sponsorId } : {}),
      });
      onClose();
    } catch {
      // Kept open with inline error
    } finally {
      onBusyChange(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="space-y-4">
      <DialogHeader>
        <DialogTitle>Add access entry</DialogTitle>
        <DialogDescription>
          {canAssignOc
            ? "Grant sign-in access to a participant, sponsor, or organizer email."
            : "Grant sign-in access to a participant or sponsor email."}
        </DialogDescription>
      </DialogHeader>

      <div className="space-y-2">
        <Label htmlFor="add-access-email">Email address</Label>
        <Input
          id="add-access-email"
          type="email"
          required
          maxLength={254}
          value={email}
          placeholder="builder@example.com"
          onChange={(e) => setEmail(e.target.value)}
        />
      </div>

      <div className="space-y-2">
        <Label htmlFor="add-access-role">Role</Label>
        <SimpleSelect
          id="add-access-role"
          value={role}
          onValueChange={(value) => setRole(value as AssignableRole)}
          options={[
            { value: "PARTICIPANT", label: "Participant" },
            { value: "SPONSOR", label: "Sponsor" },
            ...(canAssignOc ? [{ value: "OC", label: "Organizer" }] : []),
          ]}
          className="w-full"
        />
      </div>

      {role === "SPONSOR" && (
        <div className="space-y-2">
          <Label htmlFor="add-access-sponsor">Sponsor organization</Label>
          <SimpleSelect
            id="add-access-sponsor"
            required
            value={sponsorId}
            placeholder="Select sponsor"
            onValueChange={setSponsorId}
            options={sponsors.map((s) => ({ value: s.id, label: s.name }))}
            className="w-full"
          />
          {sponsors.length === 0 && (
            <p className="text-xs text-warning">
              {canAssignOc
                ? "Create a sponsor organization first on the Sponsors page."
                : "A sponsor organization must be created first."}
            </p>
          )}
        </div>
      )}

      {createMutation.error && (
        <p role="alert" className="text-xs text-destructive">
          {createMutation.error.message}
        </p>
      )}

      <DialogFooter>
        <Button
          type="button"
          variant="ghost"
          disabled={createMutation.isPending}
          onClick={onClose}
        >
          Cancel
        </Button>
        <Button
          type="submit"
          disabled={!canSubmit}
          aria-busy={createMutation.isPending}
        >
          {createMutation.isPending && (
            <Loader2
              className="size-4 animate-spin"
              strokeWidth={1.5}
              aria-hidden="true"
            />
          )}
          <span>Add entry</span>
        </Button>
      </DialogFooter>
    </form>
  );
}

function BulkImportForm({
  onClose,
  onBusyChange,
}: {
  onClose: () => void;
  onBusyChange: (busy: boolean) => void;
}) {
  const importMutation = useImportAdminAccess();
  const [rawEmails, setRawEmails] = useState("");
  const [preview, setPreview] = useState<ImportAccessResponse | null>(null);

  const emails = useMemo(() => parseBulkEmails(rawEmails), [rawEmails]);

  const runPreview = async () => {
    if (emails.length === 0) return;
    onBusyChange(true);
    try {
      const res = await importMutation.mutateAsync({ emails, dryRun: true });
      setPreview(res);
    } catch {
      // Displayed inline
    } finally {
      onBusyChange(false);
    }
  };

  const commitImport = async () => {
    if (emails.length === 0) return;
    onBusyChange(true);
    try {
      const res = await importMutation.mutateAsync({ emails, dryRun: false });
      setPreview(res);
    } catch {
      // Displayed inline
    } finally {
      onBusyChange(false);
    }
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <SheetHeader>
        <SheetTitle>Bulk import participants</SheetTitle>
        <SheetDescription>
          Paste up to 1,000 participant emails separated by lines or commas.
          Preview before committing.
        </SheetDescription>
      </SheetHeader>

      <SheetBody className="space-y-4">

      <div className="space-y-2">
        <div className="flex items-center justify-between">
          <Label htmlFor="bulk-import-emails">Emails</Label>
          <span className="font-mono text-xs text-muted-foreground tabular-nums">
            {emails.length}/1000
          </span>
        </div>
        <Textarea
          id="bulk-import-emails"
          rows={6}
          value={rawEmails}
          disabled={importMutation.isPending}
          placeholder={"alice@example.com\nbob@example.com"}
          className="font-mono text-xs"
          onChange={(e) => {
            setPreview(null);
            setRawEmails(e.target.value);
          }}
        />
      </div>

      {preview && (
        <div className="space-y-3 border-t border-border pt-4">
          <p className="text-xs font-medium text-foreground">
            {preview.dryRun ? "Dry-run preview" : "Import completed"}
          </p>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-2 font-mono text-xs tabular-nums sm:grid-cols-3">
            <div className="flex justify-between">
              <dt className="text-muted-foreground">Created</dt>
              <dd className="text-primary">{preview.counts.created}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-muted-foreground">Already active</dt>
              <dd>{preview.counts.alreadyActive}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-muted-foreground">Duplicates</dt>
              <dd>{preview.counts.duplicateInput}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-muted-foreground">Invalid</dt>
              <dd className="text-destructive">
                {preview.counts.invalidEmail}
              </dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-muted-foreground">Revoked exists</dt>
              <dd className="text-warning">{preview.counts.revokedExists}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-muted-foreground">Role conflict</dt>
              <dd className="text-warning">{preview.counts.roleConflict}</dd>
            </div>
          </dl>
          {preview.results.some((r) => r.outcome !== "CREATED") && (
            <div className="max-h-36 space-y-1 overflow-y-auto border-t border-border pt-2">
              {preview.results
                .filter((r) => r.outcome !== "CREATED")
                .map((row, idx) => (
                  <div
                    key={`${row.email}-${idx}`}
                    className="flex items-center justify-between gap-2 font-mono text-[11px]"
                  >
                    <span className="truncate text-foreground">
                      {row.email}
                    </span>
                    <span className="shrink-0 text-muted-foreground">
                      {row.outcome.replaceAll("_", " ").toLowerCase()}
                    </span>
                  </div>
                ))}
            </div>
          )}
        </div>
      )}

      {importMutation.error && (
        <Alert variant="destructive">
          <AlertDescription>{importMutation.error.message}</AlertDescription>
        </Alert>
      )}
      </SheetBody>

      <SheetFooter>
        <Button
          type="button"
          variant="ghost"
          disabled={importMutation.isPending}
          onClick={onClose}
        >
          {preview && !preview.dryRun ? "Close" : "Cancel"}
        </Button>
        {(!preview || preview.dryRun) && (
          <Button
            type="button"
            variant="outline"
            disabled={
              importMutation.isPending ||
              emails.length === 0 ||
              emails.length > 1000
            }
            aria-busy={importMutation.isPending}
            onClick={() => void runPreview()}
          >
            {importMutation.isPending && (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Preview</span>
          </Button>
        )}
        {preview?.dryRun && preview.counts.created > 0 && (
          <Button
            type="button"
            disabled={importMutation.isPending}
            aria-busy={importMutation.isPending}
            onClick={() => void commitImport()}
          >
            {importMutation.isPending && (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Confirm import ({preview.counts.created})</span>
          </Button>
        )}
      </SheetFooter>
    </div>
  );
}

function RowActionModalForm({
  action,
  sponsors,
  onClose,
  onBusyChange,
}: {
  action: NonNullable<RowAction>;
  sponsors: SponsorDto[];
  onClose: () => void;
  onBusyChange: (busy: boolean) => void;
}) {
  const emailMutation = useUpdateAdminAccessEmail();
  const roleMutation = useUpdateAdminAccessRole();
  const revokeMutation = useRevokeAdminAccess();
  const restoreMutation = useRestoreAdminAccess();
  const disableMutation = useDisableAdminUser();
  const enableMutation = useEnableAdminUser();

  const [email, setEmail] = useState(action.entry.email);
  const [role, setRole] = useState<AssignableRole>(
    action.entry.role === "ADMIN" ? "OC" : action.entry.role,
  );
  const [sponsorId, setSponsorId] = useState(action.entry.sponsorId ?? "");
  const [reason, setReason] = useState("");

  const busy =
    emailMutation.isPending ||
    roleMutation.isPending ||
    revokeMutation.isPending ||
    restoreMutation.isPending ||
    disableMutation.isPending ||
    enableMutation.isPending;

  const activeError =
    emailMutation.error ??
    roleMutation.error ??
    revokeMutation.error ??
    restoreMutation.error ??
    disableMutation.error ??
    enableMutation.error;

  const isDirty =
    action.kind === "email"
      ? email.trim().toLowerCase() !== action.entry.email.toLowerCase()
      : action.kind === "role"
        ? role !== action.entry.role ||
          (role === "SPONSOR" ? sponsorId : "") !==
            (action.entry.sponsorId ?? "")
        : true;

  const canSubmit =
    !busy &&
    reason.trim().length > 0 &&
    isDirty &&
    (action.kind !== "role" || role !== "SPONSOR" || sponsorId.length > 0) &&
    (action.kind !== "email" || email.trim().length > 0);

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!canSubmit) return;
    const trimmedReason = reason.trim();
    onBusyChange(true);
    try {
      if (action.kind === "email") {
        await emailMutation.mutateAsync({
          accessId: action.entry.id,
          payload: { email: email.trim(), reason: trimmedReason },
        });
      } else if (action.kind === "role") {
        await roleMutation.mutateAsync({
          accessId: action.entry.id,
          payload: {
            role,
            ...(role === "SPONSOR" ? { sponsorId } : {}),
            reason: trimmedReason,
          },
        });
      } else if (action.kind === "revoke") {
        await revokeMutation.mutateAsync({
          accessId: action.entry.id,
          payload: { reason: trimmedReason },
        });
      } else if (action.kind === "restore") {
        await restoreMutation.mutateAsync({
          accessId: action.entry.id,
          payload: { reason: trimmedReason },
        });
      } else if (action.kind === "disable" && action.entry.userId) {
        await disableMutation.mutateAsync({
          userId: action.entry.userId,
          payload: { reason: trimmedReason },
        });
      } else if (action.kind === "enable" && action.entry.userId) {
        await enableMutation.mutateAsync({
          userId: action.entry.userId,
          payload: { reason: trimmedReason },
        });
      }
      onClose();
    } catch {
      // Kept open with inline error
    } finally {
      onBusyChange(false);
    }
  };

  const titles: Record<NonNullable<RowAction>["kind"], string> = {
    email: "Fix email address?",
    role: "Change role?",
    revoke: "Revoke access?",
    restore: "Restore access?",
    disable: "Disable user account?",
    enable: "Enable user account?",
  };

  const descriptions: Record<NonNullable<RowAction>["kind"], string> = {
    email: `Update the email address for ${action.entry.email} before they sign in.`,
    role: `Changing the role for ${action.entry.email} immediately signs them out of all devices.`,
    revoke: `Revoking ${action.entry.email} blocks sign-in and ends all active sessions.`,
    restore: `Restoring ${action.entry.email} allows them to sign in again. Old sessions stay revoked.`,
    disable: `Disabling the account for ${action.entry.email} immediately revokes all active sessions.`,
    enable: `Re-enabling the account for ${action.entry.email} allows them to sign in again.`,
  };

  const isDestructive = action.kind === "revoke" || action.kind === "disable";

  return (
    <form onSubmit={handleSubmit} className="space-y-4">
      <DialogHeader>
        <DialogTitle>{titles[action.kind]}</DialogTitle>
        <DialogDescription>{descriptions[action.kind]}</DialogDescription>
      </DialogHeader>

      {action.kind === "email" && (
        <div className="space-y-2">
          <Label htmlFor="edit-access-email">Corrected email</Label>
          <Input
            id="edit-access-email"
            type="email"
            required
            maxLength={254}
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
        </div>
      )}

      {action.kind === "role" && (
        <>
          <div className="space-y-2">
            <Label htmlFor="edit-access-role">New role</Label>
            <SimpleSelect
              id="edit-access-role"
              value={role}
              onValueChange={(value) => setRole(value as AssignableRole)}
              options={[
                { value: "PARTICIPANT", label: "Participant" },
                { value: "SPONSOR", label: "Sponsor" },
                { value: "OC", label: "Organizer" },
              ]}
              className="w-full"
            />
          </div>
          {role === "SPONSOR" && (
            <div className="space-y-2">
              <Label htmlFor="edit-access-sponsor">Sponsor organization</Label>
              <SimpleSelect
                id="edit-access-sponsor"
                required
                value={sponsorId}
                placeholder="Select sponsor"
                onValueChange={setSponsorId}
                options={sponsors.map((s) => ({ value: s.id, label: s.name }))}
                className="w-full"
              />
            </div>
          )}
        </>
      )}

      <div className="space-y-2">
        <Label htmlFor="access-action-reason">Reason</Label>
        <Textarea
          id="access-action-reason"
          required
          rows={2}
          maxLength={500}
          value={reason}
          placeholder="Brief note recorded with this change"
          onChange={(e) => setReason(e.target.value)}
        />
      </div>

      {activeError && (
        <p role="alert" className="text-xs text-destructive">
          {activeError.message}
        </p>
      )}

      <DialogFooter>
        <Button type="button" variant="ghost" disabled={busy} onClick={onClose}>
          Cancel
        </Button>
        <Button
          type="submit"
          variant={isDestructive ? "destructive" : "default"}
          disabled={!canSubmit}
          aria-busy={busy}
        >
          {busy && (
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
  );
}

export function AdminAccessView({
  mode = "ADMIN",
  index = "03",
}: {
  mode?: "ADMIN" | "OC";
  index?: string;
}) {
  const isAdmin = mode === "ADMIN";
  const [search, setSearch] = useState("");
  const [roleFilter, setRoleFilter] = useState<PlatformRole | "ALL">("ALL");
  const [statusFilter, setStatusFilter] = useState<AccessStatusFilter | "ALL">(
    "ALL",
  );
  const [page, setPage] = useState(1);

  const [addOpen, setAddOpen] = useState(false);
  const [importOpen, setImportOpen] = useState(false);
  const [rowAction, setRowAction] = useState<RowAction>(null);
  const [modalBusy, setModalBusy] = useState(false);

  const accessQuery = useAdminAccess({
    q: search,
    role: roleFilter === "ALL" ? undefined : roleFilter,
    status: statusFilter === "ALL" ? undefined : statusFilter,
    page,
    limit: 25,
  });
  const sponsorsQuery = useAdminSponsors({ limit: 100 });

  const sponsorNameById = useMemo(() => {
    const map = new Map<string, string>();
    for (const s of sponsorsQuery.data?.items ?? []) {
      map.set(s.id, s.name);
    }
    return map;
  }, [sponsorsQuery.data]);

  const hasFilters =
    search.length > 0 || roleFilter !== "ALL" || statusFilter !== "ALL";
  return (
    <div>
      <PageHeader
        index={index}
        title="Access"
        description="Manage invitations, roles, and account access."
        actions={
          <>
            <Button
              type="button"
              variant="outline"
              onClick={() => setImportOpen(true)}
            >
              <Upload className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Bulk import</span>
            </Button>
            <Button type="button" onClick={() => setAddOpen(true)}>
              <Plus className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Add entry</span>
            </Button>
          </>
        }
      />

      <main className="space-y-6">
        <div className="staff-filters">
          <div className="relative w-full max-w-sm">
            <Search
              className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <Input
              value={search}
              aria-label="Search by email"
              placeholder="Search by email"
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              className="pl-9"
            />
          </div>

          <SimpleSelect
            ariaLabel="Filter by role"
            value={roleFilter}
            onValueChange={(value) => {
              setRoleFilter(value as PlatformRole | "ALL");
              setPage(1);
            }}
            options={[
              { value: "ALL", label: "All roles" },
              { value: "PARTICIPANT", label: "Participant" },
              { value: "SPONSOR", label: "Sponsor" },
              ...(isAdmin ? [{ value: "OC", label: "Organizer" }] : []),
            ]}
          />

          <SimpleSelect
            ariaLabel="Filter by status"
            value={statusFilter}
            onValueChange={(value) => {
              setStatusFilter(value as AccessStatusFilter | "ALL");
              setPage(1);
            }}
            options={[
              { value: "ALL", label: "All statuses" },
              { value: "ACTIVE", label: "Active" },
              { value: "REVOKED", label: "Revoked" },
            ]}
          />
          {hasFilters && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={() => {
                setSearch("");
                setRoleFilter("ALL");
                setStatusFilter("ALL");
                setPage(1);
              }}
            >
              Clear filters
            </Button>
          )}
        </div>

        {(accessQuery.isPending || accessQuery.isPlaceholderData) && (
          <ListLoading label="Loading access" />
        )}
        {!accessQuery.isPending && accessQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {accessQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={accessQuery.isFetching}
              aria-busy={accessQuery.isFetching}
              onClick={() => void accessQuery.refetch()}
            >
              {accessQuery.isFetching && (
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

        {accessQuery.data && !accessQuery.isPlaceholderData && (
          <>
            {accessQuery.data.items.length === 0 ? (
              <div className="border-t border-border py-12 text-center text-sm text-muted-foreground">
                {hasFilters
                  ? "No results match your filters"
                  : "No invitations yet"}
              </div>
            ) : (
              <div className="staff-results">
                <Table>
                  <TableHeader>
                    <TableRow className="text-xs text-muted-foreground hover:bg-transparent">
                      <TableHead>Email</TableHead>
                      <TableHead>Role</TableHead>
                      <TableHead>Organization</TableHead>
                      <TableHead>Status</TableHead>
                      <TableHead>Account</TableHead>
                      <TableHead className="text-right">Actions</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {accessQuery.data.items.map((entry) => {
                      const isRevoked = entry.revokedAt !== null;
                      const isBound = entry.userId !== null;
                      const isDisabled = Boolean(entry.userDisabledAt);
                      const orgName = entry.sponsorId
                        ? (sponsorNameById.get(entry.sponsorId) ?? "Sponsor")
                        : "—";

                      return (
                        <TableRow key={entry.id}>
                          <TableCell
                            data-label="Email"
                            className="font-mono text-xs text-foreground"
                          >
                            {entry.email}
                          </TableCell>
                          <TableCell
                            data-label="Role"
                            className="text-xs text-foreground"
                          >
                            <Badge variant="outline">
                              {roleLabel(entry.role)}
                            </Badge>
                          </TableCell>
                          <TableCell
                            data-label="Organization"
                            className="text-xs text-muted-foreground"
                          >
                            {orgName}
                          </TableCell>
                          <TableCell data-label="Status">
                            <Badge
                              variant={isRevoked ? "destructive" : "default"}
                            >
                              {isRevoked ? "Revoked" : "Active"}
                            </Badge>
                          </TableCell>
                          <TableCell
                            data-label="Account"
                            className="font-mono text-xs text-muted-foreground"
                          >
                            {isBound ? (
                              <Badge
                                variant={isDisabled ? "destructive" : "secondary"}
                              >
                                {isDisabled ? "Disabled" : "Signed in"}
                              </Badge>
                            ) : (
                              "Pending"
                            )}
                          </TableCell>
                          <TableCell data-label="Actions" className="text-right">
                            <DropdownMenu>
                              <DropdownMenuTrigger
                                render={
                                  <Button
                                    variant="outline"
                                    size="icon"
                                    aria-label={`Actions for ${entry.email}`}
                                  />
                                }
                              >
                                <Ellipsis aria-hidden="true" />
                              </DropdownMenuTrigger>
                              <DropdownMenuContent
                                align="end"
                                className="staff-menu w-48"
                              >
                                {!isRevoked && !isBound && (
                                  <DropdownMenuItem
                                    onClick={() =>
                                      setRowAction({ kind: "email", entry })
                                    }
                                  >
                                    Edit email
                                  </DropdownMenuItem>
                                )}
                                {!isRevoked && isAdmin && (
                                  <DropdownMenuItem
                                    onClick={() =>
                                      setRowAction({ kind: "role", entry })
                                    }
                                  >
                                    Change role
                                  </DropdownMenuItem>
                                )}
                                {isRevoked ? (
                                  <DropdownMenuItem
                                    onClick={() =>
                                      setRowAction({ kind: "restore", entry })
                                    }
                                  >
                                    Restore access
                                  </DropdownMenuItem>
                                ) : (
                                  <DropdownMenuItem
                                    variant="destructive"
                                    onClick={() =>
                                      setRowAction({ kind: "revoke", entry })
                                    }
                                  >
                                    Revoke access
                                  </DropdownMenuItem>
                                )}
                                {isBound && isAdmin && (
                                  isDisabled ? (
                                    <DropdownMenuItem
                                      onClick={() =>
                                        setRowAction({ kind: "enable", entry })
                                      }
                                    >
                                      Enable account
                                    </DropdownMenuItem>
                                  ) : (
                                    <DropdownMenuItem
                                      variant="destructive"
                                      onClick={() =>
                                        setRowAction({ kind: "disable", entry })
                                      }
                                    >
                                      Disable account
                                    </DropdownMenuItem>
                                  )
                                )}
                              </DropdownMenuContent>
                            </DropdownMenu>{" "}
                          </TableCell>
                        </TableRow>
                      );
                    })}
                  </TableBody>
                </Table>
              </div>
            )}

            <PaginationBar
              pagination={accessQuery.data.pagination}
              onPageChange={setPage}
              disabled={accessQuery.isFetching}
            />
          </>
        )}
      </main>

      <Dialog
        open={addOpen}
        onOpenChange={(open) => {
          if (!open && !modalBusy) setAddOpen(false);
        }}
      >
        <DialogContent className="sm:max-w-md">
          <AddAccessForm
            key={addOpen ? "open" : "closed"}
            sponsors={sponsorsQuery.data?.items ?? []}
            onClose={() => setAddOpen(false)}
            onBusyChange={setModalBusy}
            canAssignOc={isAdmin}
          />
        </DialogContent>
      </Dialog>

      <Sheet
        open={importOpen}
        onOpenChange={(open) => {
          if (!open && !modalBusy) setImportOpen(false);
        }}
      >
        <SheetContent className="sm:max-w-lg">
          <BulkImportForm
            key={importOpen ? "open" : "closed"}
            onClose={() => setImportOpen(false)}
            onBusyChange={setModalBusy}
          />
        </SheetContent>
      </Sheet>

      <Dialog
        open={rowAction !== null}
        onOpenChange={(open) => {
          if (!open && !modalBusy) setRowAction(null);
        }}
      >
        <DialogContent className="sm:max-w-md">
          {rowAction && (
            <RowActionModalForm
              key={`${rowAction.kind}-${rowAction.entry.id}`}
              action={rowAction}
              sponsors={sponsorsQuery.data?.items ?? []}
              onClose={() => setRowAction(null)}
              onBusyChange={setModalBusy}
            />
          )}
        </DialogContent>
      </Dialog>
    </div>
  );
}

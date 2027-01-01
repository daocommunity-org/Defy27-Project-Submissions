"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { notFound, useRouter } from "next/navigation";
import { LayoutGrid, Loader2, LogOut } from "lucide-react";

import { SignOutDialog } from "@/components/auth/sign-out-dialog";
import { Button, buttonVariants } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Skeleton } from "@/components/ui/skeleton";
import { useLogout, useLogoutAll } from "@/hooks/mutations/use-logout";
import { useMe } from "@/hooks/queries/use-me";
import { cn } from "@/lib/utils";
import { roleLabel, type PlatformRole } from "@/types/api/common";

interface SessionPortalShellProps {
  expectedRole: PlatformRole;
  title: string;
}

const PORTAL_DESCRIPTIONS: Record<PlatformRole, string> = {
  ADMIN: "Manage event configuration, tracks, sponsors, and project reviews",
  OC: "Coordinate teams, sponsors, and participant access across the event",
  SPONSOR: "Review submitted projects and manage your track evaluations",
  PARTICIPANT: "Manage your team and submit your project before the deadline",
};

function getInitials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return "?";
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase();
}

export function SessionPortalShell({
  expectedRole,
  title,
}: SessionPortalShellProps) {
  const router = useRouter();
  const { data: me, error, isPending, isFetching, refetch } = useMe();
  const logoutMutation = useLogout();
  const logoutAllMutation = useLogoutAll();
  const [failedAvatarUrl, setFailedAvatarUrl] = useState<string | null>(null);
  const [confirmSignOut, setConfirmSignOut] = useState(false);
  const [confirmLogoutAll, setConfirmLogoutAll] = useState(false);

  const isStaffPortal = expectedRole === "ADMIN" || expectedRole === "OC";

  useEffect(() => {
    if (error?.status === 401 && !isStaffPortal) {
      router.replace("/login");
    }
  }, [error, isStaffPortal, router]);

  // Conceal restricted portals: render the generic [404] page instead of "Access denied"
  // or revealing staff routes exist.
  if (me && me.role !== expectedRole) {
    notFound();
  }
  if (error?.status === 401 && isStaffPortal) {
    notFound();
  }

  const busy = logoutMutation.isPending || logoutAllMutation.isPending;
  const actionError =
    logoutMutation.error?.message ?? logoutAllMutation.error?.message ?? null;
  const authorizedMe = me && me.role === expectedRole ? me : null;
  const portalName = roleLabel(expectedRole);

  return (
    <div className="flex min-h-screen bg-background text-foreground">
      <aside className="hidden w-60 shrink-0 flex-col justify-between border-r border-sidebar-border bg-sidebar p-4 md:flex">
        <div className="space-y-6">
          <div className="flex items-center justify-between px-2">
            <div className="flex items-center gap-2">
              <span className="size-2 bg-primary" aria-hidden="true" />
              <span className="text-sm font-medium text-sidebar-foreground">
                Defy &apos;27
              </span>
            </div>
            {authorizedMe ? (
              <span className="font-mono text-xs text-muted-foreground">
                {portalName}
              </span>
            ) : (
              <Skeleton className="h-3 w-16 rounded-sm bg-card" />
            )}
          </div>

          <nav aria-label="Portal navigation" className="space-y-1">
            <div className="flex h-9 items-center gap-2 rounded-sm border border-border bg-card px-3 text-sm font-medium text-foreground">
              <LayoutGrid
                className="size-4 shrink-0 text-foreground"
                strokeWidth={1.5}
                aria-hidden="true"
              />
              <span>Overview</span>
            </div>
          </nav>
        </div>

        <div className="space-y-3 border-t border-sidebar-border pt-4">
          {authorizedMe ? (
            <div className="flex items-center gap-2 px-1">
              {authorizedMe.user.avatarUrl &&
              failedAvatarUrl !== authorizedMe.user.avatarUrl ? (
                /* eslint-disable-next-line @next/next/no-img-element */
                <img
                  src={authorizedMe.user.avatarUrl}
                  alt={authorizedMe.user.displayName}
                  referrerPolicy="no-referrer"
                  onError={() =>
                    setFailedAvatarUrl(authorizedMe.user.avatarUrl)
                  }
                  className="size-8 shrink-0 rounded-sm border border-border object-cover"
                />
              ) : (
                <div className="flex size-8 shrink-0 items-center justify-center rounded-sm border border-border bg-secondary font-mono text-xs font-medium text-primary">
                  {getInitials(authorizedMe.user.displayName)}
                </div>
              )}
              <div className="min-w-0">
                <p className="truncate text-sm font-medium text-foreground">
                  {authorizedMe.user.displayName}
                </p>
                <p className="truncate text-xs text-muted-foreground">
                  {authorizedMe.user.email}
                </p>
              </div>
            </div>
          ) : (
            <div
              className="flex items-center gap-2 px-1"
              aria-busy="true"
              aria-label="Loading profile"
            >
              <Skeleton className="size-8 shrink-0 rounded-sm bg-card" />
              <div className="flex-1 space-y-1">
                <Skeleton className="h-3 w-24 rounded-sm bg-card" />
                <Skeleton className="h-3 w-32 rounded-sm bg-card" />
              </div>
            </div>
          )}

          <button
            type="button"
            disabled={busy || !authorizedMe}
            aria-busy={logoutMutation.isPending}
            onClick={() => {
              logoutMutation.reset();
              setConfirmSignOut(true);
            }}
            className="flex h-9 w-full items-center gap-2 rounded-sm px-3 text-sm text-muted-foreground transition-colors hover:bg-card hover:text-foreground disabled:cursor-not-allowed disabled:opacity-50"
          >
            {logoutMutation.isPending ? (
              <Loader2
                className="size-4 shrink-0 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            ) : (
              <LogOut
                className="size-4 shrink-0"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Sign out</span>
          </button>
        </div>
      </aside>

      <div className="flex min-w-0 flex-1 flex-col">
        <header className="flex h-14 items-center justify-between border-b border-border bg-card px-4 md:hidden">
          <div className="flex items-center gap-2">
            <span className="size-2 bg-primary" aria-hidden="true" />
            <span className="text-sm font-medium text-foreground">
              Defy &apos;27
            </span>
          </div>
          <Button
            variant="ghost"
            size="sm"
            disabled={busy || !authorizedMe}
            aria-busy={logoutMutation.isPending}
            onClick={() => {
              logoutMutation.reset();
              setConfirmSignOut(true);
            }}
            className="text-muted-foreground hover:text-foreground"
          >
            {logoutMutation.isPending ? (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            ) : (
              <LogOut
                className="size-4"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Sign out</span>
          </Button>
        </header>

        <div className="border-b border-border">
          <div className="w-full px-6 py-4 sm:px-8">
            {authorizedMe ? (
              <>
                <h1 className="text-2xl font-medium tracking-tight text-foreground">
                  {title}
                </h1>
                <p className="mt-1 text-sm text-muted-foreground">
                  {PORTAL_DESCRIPTIONS[expectedRole]}
                </p>
              </>
            ) : (
              <div className="space-y-2" aria-busy="true">
                <Skeleton className="h-8 w-44 rounded-sm bg-card" />
                <Skeleton className="h-4 w-80 rounded-sm bg-card" />
              </div>
            )}
          </div>
        </div>

        <main className="w-full flex-1 px-6 py-8 sm:px-8">
          {(isPending || (me && !authorizedMe)) && (
            <div
              className="space-y-10"
              aria-busy="true"
              aria-label="Loading workspace"
            >
              <div className="space-y-3">
                <Skeleton className="h-4 w-24 rounded-sm bg-card" />
                <div className="border-t border-border">
                  {[0, 1, 2].map((row) => (
                    <div
                      key={row}
                      className="flex items-center justify-between border-b border-border py-4"
                    >
                      <Skeleton className="h-4 w-20 rounded-sm bg-card" />
                      <Skeleton className="h-4 w-48 rounded-sm bg-card" />
                    </div>
                  ))}
                </div>
              </div>
              <div className="flex items-center justify-between border-t border-border pt-6">
                <div className="space-y-2">
                  <Skeleton className="h-4 w-32 rounded-sm bg-card" />
                  <Skeleton className="h-4 w-64 rounded-sm bg-card" />
                </div>
                <Skeleton className="h-8 w-36 rounded-sm bg-card" />
              </div>
            </div>
          )}

          {!isPending && !me && error && error.status !== 401 && (
            <div
              role="alert"
              className="max-w-lg space-y-4 rounded-sm border border-destructive/60 bg-card p-6"
            >
              <div className="space-y-1">
                <p className="text-sm font-medium text-destructive">
                  Unable to load your workspace
                </p>
                <p className="text-sm text-muted-foreground">{error.message}</p>
              </div>
              <div className="flex flex-wrap gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  disabled={isFetching}
                  aria-busy={isFetching}
                  onClick={() => refetch()}
                >
                  {isFetching && (
                    <Loader2
                      className="size-4 animate-spin"
                      strokeWidth={1.5}
                      aria-hidden="true"
                    />
                  )}
                  <span>Retry</span>
                </Button>
                <Link
                  href="/login"
                  className={cn(
                    buttonVariants({ variant: "ghost", size: "sm" }),
                  )}
                >
                  Back to sign in
                </Link>
              </div>
            </div>
          )}

          {authorizedMe && (
            <div className="space-y-10">
              <section aria-labelledby="account-heading">
                <h2
                  id="account-heading"
                  className="text-sm font-medium text-foreground"
                >
                  Account
                </h2>
                <dl className="mt-3 border-t border-border">
                  <div className="flex flex-col gap-1 border-b border-border py-4 sm:flex-row sm:items-center sm:justify-between">
                    <dt className="text-sm text-muted-foreground">Name</dt>
                    <dd className="text-sm text-foreground">
                      {authorizedMe.user.displayName}
                    </dd>
                  </div>
                  <div className="flex flex-col gap-1 border-b border-border py-4 sm:flex-row sm:items-center sm:justify-between">
                    <dt className="text-sm text-muted-foreground">Email</dt>
                    <dd className="text-sm text-foreground">
                      {authorizedMe.user.email}
                    </dd>
                  </div>
                  <div className="flex flex-col gap-1 border-b border-border py-4 sm:flex-row sm:items-center sm:justify-between">
                    <dt className="text-sm text-muted-foreground">Portal</dt>
                    <dd className="text-sm text-foreground">{portalName}</dd>
                  </div>
                </dl>
              </section>

              <section aria-labelledby="sessions-heading">
                <div className="flex flex-col gap-4 border-t border-border pt-6 sm:flex-row sm:items-center sm:justify-between">
                  <div className="space-y-1">
                    <h2
                      id="sessions-heading"
                      className="text-sm font-medium text-foreground"
                    >
                      Active sessions
                    </h2>
                    <p className="text-sm text-muted-foreground">
                      Sign out of Defy &apos;27 across all browsers and devices
                    </p>
                  </div>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={busy}
                    onClick={() => {
                      logoutAllMutation.reset();
                      setConfirmLogoutAll(true);
                    }}
                    className="shrink-0 border-border bg-card text-foreground hover:border-destructive/60 hover:text-destructive"
                  >
                    <span>Sign out all devices</span>
                  </Button>
                </div>

                {actionError && (
                  <p role="alert" className="mt-3 text-sm text-destructive">
                    {actionError}
                  </p>
                )}
              </section>
            </div>
          )}
        </main>
      </div>

      <SignOutDialog
        open={confirmSignOut}
        onOpenChange={setConfirmSignOut}
        isPending={logoutMutation.isPending}
        error={logoutMutation.error?.message}
        onConfirm={() => logoutMutation.mutate()}
      />

      <Dialog
        open={confirmLogoutAll}
        onOpenChange={(open) => {
          if (!open && !logoutAllMutation.isPending) {
            setConfirmLogoutAll(false);
          }
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Sign out all devices</DialogTitle>
            <DialogDescription>
              This revokes every active session across all browsers and devices, including this one. You will need to sign in again.
            </DialogDescription>
          </DialogHeader>
          {logoutAllMutation.error && (
            <p role="alert" className="text-xs text-destructive">
              {logoutAllMutation.error.message}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              size="sm"
              disabled={logoutAllMutation.isPending}
              onClick={() => setConfirmLogoutAll(false)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              size="sm"
              disabled={logoutAllMutation.isPending}
              aria-busy={logoutAllMutation.isPending}
              onClick={async () => {
                try {
                  await logoutAllMutation.mutateAsync();
                  setConfirmLogoutAll(false);
                } catch {
                  // Kept open with inline error message
                }
              }}
            >
              {logoutAllMutation.isPending && (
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
    </div>
  );
}

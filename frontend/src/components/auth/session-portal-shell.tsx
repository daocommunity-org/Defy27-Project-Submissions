"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { LogOut, ShieldCheck, Terminal } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Skeleton } from "@/components/ui/skeleton";
import { getMe, logout, logoutAll } from "@/lib/api/auth";
import { ApiError } from "@/lib/api/error";
import { cn } from "@/lib/utils";
import type { MeResponse } from "@/types/api/auth";
import {
  roleDashboardPath,
  roleLabel,
  type PlatformRole,
} from "@/types/api/common";

interface SessionPortalShellProps {
  expectedRole: PlatformRole;
  title: string;
}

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
  const [me, setMe] = useState<MeResponse | null>(null);
  const [failedAvatarUrl, setFailedAvatarUrl] = useState<string | null>(null);
  const [busyAction, setBusyAction] = useState<"logout" | "logout-all" | null>(
    null,
  );
  const [actionError, setActionError] = useState<string | null>(null);
  const [reloadNonce, setReloadNonce] = useState(0);

  useEffect(() => {
    let active = true;

    getMe()
      .then((session) => {
        if (!active) return;
        if (session.role !== expectedRole) {
          router.replace(roleDashboardPath(session.role));
          return;
        }
        setActionError(null);
        setMe(session);
      })
      .catch((err: unknown) => {
        if (!active) return;
        if (err instanceof ApiError && err.status === 401) {
          router.replace("/login");
          return;
        }
        setActionError(
          err instanceof Error
            ? err.message
            : "Failed to verify active session.",
        );
      });

    return () => {
      active = false;
    };
  }, [expectedRole, router, reloadNonce]);

  async function handleSignOut(allDevices: boolean) {
    setBusyAction(allDevices ? "logout-all" : "logout");
    setActionError(null);
    try {
      if (allDevices) {
        await logoutAll();
      } else {
        await logout();
      }
      router.replace("/login");
    } catch (err: unknown) {
      if (err instanceof ApiError && err.status === 401) {
        router.replace("/login");
        return;
      }
      setActionError(
        err instanceof Error ? err.message : "Unable to sign out right now.",
      );
      setBusyAction(null);
    }
  }

  return (
    <div className="min-h-screen bg-background text-foreground">
      <header className="border-b border-border bg-card">
        <div className="mx-auto flex h-14 max-w-5xl items-center justify-between px-4 sm:px-6">
          <div className="flex items-center gap-3">
            <span className="flex items-center gap-1.5 font-mono text-xs font-bold tracking-wider text-primary uppercase">
              <Terminal className="size-3.5" aria-hidden="true" />
              Defy &apos;27
            </span>
            <Separator orientation="vertical" className="h-4 bg-border" />
            <span className="text-sm font-medium text-foreground">{title}</span>
          </div>

          <div className="flex items-center gap-2">
            {me && (
              <Badge
                variant="outline"
                className="border-primary/40 font-mono text-xs text-primary"
              >
                {roleLabel(me.role)}
              </Badge>
            )}
            <Button
              variant="outline"
              size="sm"
              disabled={busyAction !== null || !me}
              onClick={() => handleSignOut(false)}
              className="border-border bg-background text-foreground hover:bg-muted"
            >
              <LogOut className="size-3.5" aria-hidden="true" />
              <span>{busyAction === "logout" ? "Signing out..." : "Sign out"}</span>
            </Button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-5xl px-4 py-10 sm:px-6">
        {!me && !actionError && (
          <Card className="max-w-xl border-border bg-card">
            <CardHeader className="space-y-3">
              <Skeleton className="h-6 w-44 bg-muted" />
              <Skeleton className="h-4 w-72 bg-muted" />
            </CardHeader>
            <CardContent className="space-y-3">
              <Skeleton className="h-14 w-full bg-muted" />
              <Skeleton className="h-10 w-40 bg-muted" />
            </CardContent>
          </Card>
        )}

        {actionError && !me && (
          <Card role="alert" className="max-w-xl border-destructive bg-card">
            <CardHeader className="space-y-2">
              <CardTitle className="text-base text-destructive">
                Session Error
              </CardTitle>
              <CardDescription className="text-muted-foreground">
                {actionError}
              </CardDescription>
            </CardHeader>
            <CardContent className="flex flex-wrap gap-2">
              <Button
                variant="outline"
                size="sm"
                onClick={() => {
                  setActionError(null);
                  setReloadNonce((n) => n + 1);
                }}
              >
                Retry
              </Button>
              <Link
                href="/login"
                className={cn(buttonVariants({ variant: "ghost", size: "sm" }))}
              >
                Back to sign in
              </Link>
            </CardContent>
          </Card>
        )}

        {me && (
          <Card className="max-w-xl border-border bg-card">
            <CardHeader className="space-y-1">
              <div className="flex items-center gap-2 font-mono text-xs text-success">
                <ShieldCheck className="size-3.5" aria-hidden="true" />
                <span>Authenticated Session Active</span>
              </div>
              <CardTitle className="text-xl font-bold text-foreground">
                {title}
              </CardTitle>
              <CardDescription className="text-muted-foreground">
                Signed in via Google OIDC with HttpOnly session cookies and CSRF
                protection.
              </CardDescription>
            </CardHeader>

            <CardContent className="space-y-5">
              <div className="flex items-center gap-4 rounded-md border border-border bg-muted p-4">
                {me.user.avatarUrl && failedAvatarUrl !== me.user.avatarUrl ? (
                  /* eslint-disable-next-line @next/next/no-img-element */
                  <img
                    src={me.user.avatarUrl}
                    alt={me.user.displayName}
                    referrerPolicy="no-referrer"
                    onError={() => setFailedAvatarUrl(me.user.avatarUrl)}
                    className="size-12 shrink-0 rounded-full border border-border object-cover"
                  />
                ) : (
                  <div className="flex size-12 shrink-0 items-center justify-center rounded-full border border-border bg-secondary font-mono text-sm font-bold text-primary">
                    {getInitials(me.user.displayName)}
                  </div>
                )}

                <div className="min-w-0 space-y-0.5">
                  <p className="truncate text-base font-medium text-foreground">
                    {me.user.displayName}
                  </p>
                  <p className="truncate font-mono text-xs text-muted-foreground">
                    {me.user.email}
                  </p>
                </div>
              </div>

              <dl className="grid grid-cols-1 gap-3 text-xs sm:grid-cols-2">
                <div className="rounded-md border border-border bg-background p-3">
                  <dt className="text-muted-foreground">Role</dt>
                  <dd className="mt-1 font-mono font-bold text-primary">
                    {me.role}
                  </dd>
                </div>
                <div className="rounded-md border border-border bg-background p-3">
                  <dt className="text-muted-foreground">User ID</dt>
                  <dd className="mt-1 truncate font-mono text-foreground">
                    {me.user.id}
                  </dd>
                </div>
                {me.sponsorId && (
                  <div className="rounded-md border border-border bg-background p-3 sm:col-span-2">
                    <dt className="text-muted-foreground">Sponsor Org ID</dt>
                    <dd className="mt-1 truncate font-mono text-foreground">
                      {me.sponsorId}
                    </dd>
                  </div>
                )}
              </dl>

              {actionError && (
                <p role="alert" className="text-xs text-destructive">
                  {actionError}
                </p>
              )}

              <Separator className="bg-border" />

              <div className="flex items-center justify-between gap-2">
                <span className="text-xs text-muted-foreground">
                  Revoke sessions across all browsers and devices
                </span>
                <Button
                  variant="destructive"
                  size="sm"
                  disabled={busyAction !== null}
                  onClick={() => handleSignOut(true)}
                >
                  {busyAction === "logout-all"
                    ? "Signing out all..."
                    : "Sign out all devices"}
                </Button>
              </div>
            </CardContent>
          </Card>
        )}
      </main>
    </div>
  );
}

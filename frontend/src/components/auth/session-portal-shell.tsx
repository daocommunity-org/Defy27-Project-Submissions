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
import { useLogout, useLogoutAll } from "@/hooks/mutations/use-logout";
import { useMe } from "@/hooks/queries/use-me";
import { cn } from "@/lib/utils";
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
  const { data: me, error, isPending, refetch } = useMe();
  const logoutMutation = useLogout();
  const logoutAllMutation = useLogoutAll();
  const [failedAvatarUrl, setFailedAvatarUrl] = useState<string | null>(null);

  useEffect(() => {
    if (error?.status === 401) {
      router.replace("/login");
      return;
    }
    if (me && me.role !== expectedRole) {
      router.replace(roleDashboardPath(me.role));
    }
  }, [me, error, expectedRole, router]);

  const busy = logoutMutation.isPending || logoutAllMutation.isPending;
  const actionError =
    logoutMutation.error?.message ?? logoutAllMutation.error?.message ?? null;
  const authorizedMe = me && me.role === expectedRole ? me : null;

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
            {authorizedMe && (
              <Badge
                variant="outline"
                className="border-primary/40 font-mono text-xs text-primary"
              >
                {roleLabel(authorizedMe.role)}
              </Badge>
            )}
            <Button
              variant="outline"
              size="sm"
              disabled={busy || !authorizedMe}
              onClick={() => logoutMutation.mutate()}
              className="border-border bg-background text-foreground hover:bg-muted"
            >
              <LogOut className="size-3.5" aria-hidden="true" />
              <span>
                {logoutMutation.isPending ? "Signing out..." : "Sign out"}
              </span>
            </Button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-5xl px-4 py-10 sm:px-6">
        {(isPending || (me && !authorizedMe)) && (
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

        {!isPending && !me && error && error.status !== 401 && (
          <Card role="alert" className="max-w-xl border-destructive bg-card">
            <CardHeader className="space-y-2">
              <CardTitle className="text-base text-destructive">
                Session Error
              </CardTitle>
              <CardDescription className="text-muted-foreground">
                {error.message}
              </CardDescription>
            </CardHeader>
            <CardContent className="flex flex-wrap gap-2">
              <Button variant="outline" size="sm" onClick={() => refetch()}>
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

        {authorizedMe && (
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
                    className="size-12 shrink-0 rounded-full border border-border object-cover"
                  />
                ) : (
                  <div className="flex size-12 shrink-0 items-center justify-center rounded-full border border-border bg-secondary font-mono text-sm font-bold text-primary">
                    {getInitials(authorizedMe.user.displayName)}
                  </div>
                )}

                <div className="min-w-0 space-y-0.5">
                  <p className="truncate text-base font-medium text-foreground">
                    {authorizedMe.user.displayName}
                  </p>
                  <p className="truncate font-mono text-xs text-muted-foreground">
                    {authorizedMe.user.email}
                  </p>
                </div>
              </div>

              <dl className="grid grid-cols-1 gap-3 text-xs sm:grid-cols-2">
                <div className="rounded-md border border-border bg-background p-3">
                  <dt className="text-muted-foreground">Role</dt>
                  <dd className="mt-1 font-mono font-bold text-primary">
                    {authorizedMe.role}
                  </dd>
                </div>
                <div className="rounded-md border border-border bg-background p-3">
                  <dt className="text-muted-foreground">User ID</dt>
                  <dd className="mt-1 truncate font-mono text-foreground">
                    {authorizedMe.user.id}
                  </dd>
                </div>
                {authorizedMe.sponsorId && (
                  <div className="rounded-md border border-border bg-background p-3 sm:col-span-2">
                    <dt className="text-muted-foreground">Sponsor Org ID</dt>
                    <dd className="mt-1 truncate font-mono text-foreground">
                      {authorizedMe.sponsorId}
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
                  disabled={busy}
                  onClick={() => logoutAllMutation.mutate()}
                >
                  {logoutAllMutation.isPending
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

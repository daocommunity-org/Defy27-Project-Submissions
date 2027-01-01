"use client";

import { useState, type ReactNode } from "react";
import Link from "next/link";
import { notFound, usePathname } from "next/navigation";
import {
  Building2,
  CalendarClock,
  FileCode2,
  KeyRound,
  LayoutGrid,
  Loader2,
  LogOut,
  Trophy,
  UserRound,
  Users,
} from "lucide-react";

import { Button, buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useLogout } from "@/hooks/mutations/use-logout";
import { useMe } from "@/hooks/queries/use-me";
import { getInitials, safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";

interface NavItem {
  href: string;
  label: string;
  icon: typeof LayoutGrid;
  exact?: boolean;
}

const ADMIN_NAV: NavItem[] = [
  { href: "/admin", label: "Overview", icon: LayoutGrid, exact: true },
  { href: "/admin/event", label: "Event", icon: CalendarClock },
  { href: "/admin/access", label: "Access", icon: KeyRound },
  { href: "/admin/sponsors", label: "Sponsors", icon: Building2 },
  { href: "/admin/tracks", label: "Tracks & prizes", icon: Trophy },
  { href: "/admin/teams", label: "Teams", icon: Users },
  { href: "/admin/projects", label: "Projects", icon: FileCode2 },
  { href: "/admin/profile", label: "Profile", icon: UserRound },
];

export function AdminShell({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  const { data: me, error, isPending, isFetching, refetch } = useMe();
  const logoutMutation = useLogout();
  const [failedAvatarUrl, setFailedAvatarUrl] = useState<string | null>(null);

  // Strict staff concealment: never reveal admin console existence to unauthenticated or non-ADMIN users.
  if (
    error?.status === 401 ||
    error?.status === 403 ||
    (me && me.role !== "ADMIN")
  ) {
    notFound();
  }

  const authorizedMe = me && me.role === "ADMIN" ? me : null;
  const safeAvatarUrl = safeExternalUrl(authorizedMe?.user.avatarUrl);
  const busy = logoutMutation.isPending;

  const isNavActive = (item: NavItem) => {
    if (item.exact) return pathname === item.href;
    return pathname === item.href || pathname.startsWith(`${item.href}/`);
  };

  return (
    <div className="flex min-h-screen bg-background text-foreground">
      <aside className="sticky top-0 hidden h-screen w-52 shrink-0 flex-col justify-between border-r border-sidebar-border bg-sidebar px-3 py-4 md:flex">
        <div className="space-y-5">
          <div className="flex items-center justify-between px-2">
            <Link
              href={authorizedMe ? "/admin" : "/login"}
              className="flex items-center gap-2 text-sm font-medium text-sidebar-foreground transition-colors hover:text-primary"
            >
              <span className="size-2 bg-primary" aria-hidden="true" />
              <span>Defy &apos;27</span>
            </Link>
            {authorizedMe ? (
              <span className="font-mono text-[11px] text-muted-foreground tabular-nums">
                Admin
              </span>
            ) : (
              <Skeleton className="h-3 w-12 rounded-sm bg-card" />
            )}
          </div>

          <nav aria-label="Admin navigation" className="space-y-0.5">
            {authorizedMe
              ? ADMIN_NAV.map((item) => {
                  const Icon = item.icon;
                  const active = isNavActive(item);
                  return (
                    <Link
                      key={item.href}
                      href={item.href}
                      aria-current={active ? "page" : undefined}
                      className={cn(
                        "flex h-8 items-center justify-between rounded-sm px-2.5 text-[13px] transition-colors",
                        active
                          ? "bg-card font-medium text-foreground"
                          : "text-muted-foreground hover:bg-card/50 hover:text-foreground",
                      )}
                    >
                      <span className="flex items-center gap-2">
                        <Icon
                          className={cn(
                            "size-4 shrink-0",
                            active
                              ? "text-foreground"
                              : "text-muted-foreground",
                          )}
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                        <span className="truncate">{item.label}</span>
                      </span>
                      {active && (
                        <span
                          className="size-1.5 shrink-0 bg-primary"
                          aria-hidden="true"
                        />
                      )}
                    </Link>
                  );
                })
              : [0, 1, 2, 3, 4, 5].map((row) => (
                  <div
                    key={row}
                    className="flex h-8 items-center gap-2 px-2.5"
                    aria-hidden="true"
                  >
                    <Skeleton className="size-4 rounded-sm bg-card" />
                    <Skeleton className="h-3 w-20 rounded-sm bg-card" />
                  </div>
                ))}
          </nav>
        </div>

        <div className="space-y-2 border-t border-sidebar-border pt-3">
          {authorizedMe ? (
            <div className="flex items-center gap-2 px-1.5">
              {safeAvatarUrl && failedAvatarUrl !== safeAvatarUrl ? (
                /* eslint-disable-next-line @next/next/no-img-element */
                <img
                  src={safeAvatarUrl}
                  alt={authorizedMe.user.displayName}
                  referrerPolicy="no-referrer"
                  onError={() => setFailedAvatarUrl(safeAvatarUrl)}
                  className="size-7 shrink-0 rounded-sm border border-border object-cover"
                />
              ) : (
                <div className="flex size-7 shrink-0 items-center justify-center rounded-sm border border-border bg-secondary font-mono text-[11px] font-medium text-primary">
                  {getInitials(authorizedMe.user.displayName)}
                </div>
              )}
              <div className="min-w-0">
                <p className="truncate text-xs font-medium text-foreground">
                  {authorizedMe.user.displayName}
                </p>
                <p className="truncate text-[11px] text-muted-foreground">
                  {authorizedMe.user.email}
                </p>
              </div>
            </div>
          ) : (
            <div
              className="flex items-center gap-2 px-1.5"
              aria-busy="true"
              aria-label="Loading profile"
            >
              <Skeleton className="size-7 shrink-0 rounded-sm bg-card" />
              <div className="flex-1 space-y-1">
                <Skeleton className="h-2.5 w-20 rounded-sm bg-card" />
                <Skeleton className="h-2.5 w-28 rounded-sm bg-card" />
              </div>
            </div>
          )}

          <button
            type="button"
            disabled={busy || !authorizedMe}
            aria-busy={busy}
            onClick={() => logoutMutation.mutate()}
            className="flex h-8 w-full items-center gap-2 rounded-sm px-2.5 text-[13px] text-muted-foreground transition-colors hover:bg-card/60 hover:text-foreground disabled:cursor-not-allowed disabled:opacity-50"
          >
            {busy ? (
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
        <header className="sticky top-0 z-20 border-b border-border bg-background/95 md:hidden">
          <div className="flex h-12 items-center justify-between px-4">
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
              aria-busy={busy}
              onClick={() => logoutMutation.mutate()}
              className="text-muted-foreground hover:text-foreground"
            >
              {busy ? (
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
          </div>
          {authorizedMe && (
            <nav
              aria-label="Mobile admin navigation"
              className="flex gap-1 overflow-x-auto border-t border-border px-3 py-2"
            >
              {ADMIN_NAV.map((item) => {
                const active = isNavActive(item);
                return (
                  <Link
                    key={item.href}
                    href={item.href}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "shrink-0 rounded-sm px-2.5 py-1 text-xs transition-colors",
                      active
                        ? "bg-card font-medium text-foreground"
                        : "text-muted-foreground hover:text-foreground",
                    )}
                  >
                    {item.label}
                  </Link>
                );
              })}
            </nav>
          )}
        </header>

        <div className="min-w-0 flex-1">
          {(isPending || (me && !authorizedMe)) && (
            <div
              className="w-full space-y-8 px-6 py-8 sm:px-8"
              aria-busy="true"
              aria-label="Loading workspace"
            >
              <div className="space-y-2 border-b border-border pb-6">
                <Skeleton className="h-7 w-48 rounded-sm bg-card" />
                <Skeleton className="h-4 w-80 rounded-sm bg-card" />
              </div>
              <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
                {[0, 1, 2, 3].map((i) => (
                  <Skeleton key={i} className="h-24 w-full rounded-sm bg-card" />
                ))}
              </div>
            </div>
          )}

          {!isPending && !me && error && error.status !== 401 && (
            <div className="w-full px-6 py-10 sm:px-8">
              <div
                role="alert"
                className="max-w-lg space-y-4 rounded-sm border border-destructive/60 bg-card p-6"
              >
                <div className="space-y-1">
                  <p className="text-sm font-medium text-destructive">
                    Unable to load your workspace
                  </p>
                  <p className="text-sm text-muted-foreground">
                    {error.message}
                  </p>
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
            </div>
          )}

          {authorizedMe && children}
        </div>
      </div>
    </div>
  );
}

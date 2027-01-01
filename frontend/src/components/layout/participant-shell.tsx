"use client";

import { useEffect, useState, type ReactNode } from "react";
import Link from "next/link";
import { notFound, usePathname, useRouter } from "next/navigation";
import {
  FileCode2,
  LayoutGrid,
  Loader2,
  LogOut,
  UserRound,
  Users,
} from "lucide-react";

import { Button, buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useLogout } from "@/hooks/mutations/use-logout";
import { useMe } from "@/hooks/queries/use-me";
import { getInitials } from "@/lib/url";
import { cn } from "@/lib/utils";

interface NavItem {
  href: string;
  label: string;
  icon: typeof LayoutGrid;
  exact?: boolean;
}

const PARTICIPANT_NAV: NavItem[] = [
  { href: "/participant", label: "Overview", icon: LayoutGrid, exact: true },
  { href: "/participant/team", label: "Team", icon: Users },
  { href: "/participant/project", label: "Project", icon: FileCode2 },
  { href: "/participant/profile", label: "Profile", icon: UserRound },
];

export function ParticipantShell({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  const router = useRouter();
  const { data: me, error, isPending, isFetching, refetch } = useMe();
  const logoutMutation = useLogout();
  const [failedAvatarUrl, setFailedAvatarUrl] = useState<string | null>(null);

  useEffect(() => {
    if (error?.status === 401) {
      router.replace("/login");
    }
  }, [error, router]);

  if (me && me.role !== "PARTICIPANT") {
    notFound();
  }

  const authorizedMe = me && me.role === "PARTICIPANT" ? me : null;
  const busy = logoutMutation.isPending;

  const isNavActive = (item: NavItem) => {
    if (item.exact) return pathname === item.href;
    return pathname === item.href || pathname.startsWith(`${item.href}/`);
  };

  return (
    <div className="flex min-h-screen bg-background text-foreground">
      <aside className="sticky top-0 hidden h-screen w-60 shrink-0 flex-col justify-between border-r border-sidebar-border bg-sidebar p-4 md:flex">
        <div className="space-y-6">
          <div className="flex items-center justify-between px-2">
            <Link
              href={authorizedMe ? "/participant" : "/login"}
              className="flex items-center gap-2 text-sm font-medium text-sidebar-foreground transition-colors hover:text-primary"
            >
              <span className="size-2 bg-primary" aria-hidden="true" />
              <span>Defy &apos;27</span>
            </Link>
            {authorizedMe ? (
              <span className="font-mono text-xs text-muted-foreground tabular-nums">
                Builder
              </span>
            ) : (
              <Skeleton className="h-3 w-12 rounded-sm bg-card" />
            )}
          </div>

          <nav aria-label="Workspace navigation" className="space-y-1">
            {authorizedMe
              ? PARTICIPANT_NAV.map((item) => {
                  const Icon = item.icon;
                  const active = isNavActive(item);
                  return (
                    <Link
                      key={item.href}
                      href={item.href}
                      aria-current={active ? "page" : undefined}
                      className={cn(
                        "flex h-9 items-center justify-between rounded-sm border px-3 text-sm transition-colors",
                        active
                          ? "border-border bg-card font-medium text-foreground"
                          : "border-transparent text-muted-foreground hover:bg-card/60 hover:text-foreground",
                      )}
                    >
                      <span className="flex items-center gap-2.5">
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
                        <span>{item.label}</span>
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
              : [0, 1, 2, 3].map((row) => (
                  <div
                    key={row}
                    className="flex h-9 items-center gap-2.5 px-3"
                    aria-hidden="true"
                  >
                    <Skeleton className="size-4 rounded-sm bg-card" />
                    <Skeleton className="h-3 w-20 rounded-sm bg-card" />
                  </div>
                ))}
          </nav>
        </div>

        <div className="space-y-3 border-t border-sidebar-border pt-4">
          {authorizedMe ? (
            <div className="flex items-center gap-2.5 px-1">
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
              className="flex items-center gap-2.5 px-1"
              aria-busy="true"
              aria-label="Loading profile"
            >
              <Skeleton className="size-8 shrink-0 rounded-sm bg-card" />
              <div className="flex-1 space-y-1.5">
                <Skeleton className="h-3 w-24 rounded-sm bg-card" />
                <Skeleton className="h-3 w-32 rounded-sm bg-card" />
              </div>
            </div>
          )}

          <button
            type="button"
            disabled={busy || !authorizedMe}
            aria-busy={busy}
            onClick={() => logoutMutation.mutate()}
            className="flex h-9 w-full items-center gap-2.5 rounded-sm px-3 text-sm text-muted-foreground transition-colors hover:bg-card hover:text-foreground disabled:cursor-not-allowed disabled:opacity-50"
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
        <header className="sticky top-0 z-20 border-b border-border bg-card md:hidden">
          <div className="flex h-14 items-center justify-between px-4">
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
              aria-label="Mobile workspace navigation"
              className="flex gap-1 overflow-x-auto border-t border-border px-3 py-2"
            >
              {PARTICIPANT_NAV.map((item) => {
                const active = isNavActive(item);
                return (
                  <Link
                    key={item.href}
                    href={item.href}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "shrink-0 rounded-sm border px-3 py-1.5 text-xs transition-colors",
                      active
                        ? "border-border bg-background font-medium text-foreground"
                        : "border-transparent text-muted-foreground hover:text-foreground",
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
          {(isPending || (me && !authorizedMe) || error?.status === 401) && (
            <div
              className="mx-auto w-full max-w-6xl space-y-8 px-6 py-8 sm:px-10"
              aria-busy="true"
              aria-label="Loading workspace"
            >
              <div className="space-y-2 border-b border-border pb-6">
                <Skeleton className="h-7 w-48 rounded-sm bg-card" />
                <Skeleton className="h-4 w-80 rounded-sm bg-card" />
              </div>
              <div className="grid gap-6 md:grid-cols-2">
                <Skeleton className="h-40 w-full rounded-sm bg-card" />
                <Skeleton className="h-40 w-full rounded-sm bg-card" />
              </div>
            </div>
          )}

          {!isPending && !me && error && error.status !== 401 && (
            <div className="mx-auto w-full max-w-6xl px-6 py-10 sm:px-10">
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

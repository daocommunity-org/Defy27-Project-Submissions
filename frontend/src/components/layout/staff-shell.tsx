"use client";

import { useState, type ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { notFound, usePathname } from "next/navigation";
import { Loader2, LogOut, Menu, type LucideIcon } from "lucide-react";

import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
} from "@/components/ui/dropdown-menu";
import "./staff.css";
import { SignOutDialog } from "@/components/auth/sign-out-dialog";
import { Button, buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useLogout } from "@/hooks/mutations/use-logout";
import { useMe } from "@/hooks/queries/use-me";
import { getInitials, safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";
import type { PlatformRole } from "@/types/api/common";

export interface StaffNavItem {
  href: string;
  label: string;
  icon: LucideIcon;
  exact?: boolean;
}

interface StaffShellProps {
  expectedRole: Extract<PlatformRole, "ADMIN" | "OC">;
  badgeLabel: string;
  homeHref: string;
  navLabel: string;
  navItems: StaffNavItem[];
  children: ReactNode;
}

export function StaffShell({
  expectedRole,
  badgeLabel,
  homeHref,
  navLabel,
  navItems,
  children,
}: StaffShellProps) {
  const pathname = usePathname();
  const { data: me, error, isPending, isFetching, refetch } = useMe();
  const logoutMutation = useLogout();
  const [failedAvatarUrl, setFailedAvatarUrl] = useState<string | null>(null);
  const [confirmSignOut, setConfirmSignOut] = useState(false);

  // Strict staff concealment: never reveal console existence to unauthenticated or wrong-role users.
  if (
    error?.status === 401 ||
    error?.status === 403 ||
    (me && me.role !== expectedRole)
  ) {
    notFound();
  }

  // Show a neutral loading canvas until role verification succeeds (no sidebar, nav count, or Sign out button).
  if (isPending || (me && me.role !== expectedRole)) {
    return (
      <div
        className="flex min-h-screen w-full flex-col gap-8 bg-background px-6 py-8 sm:px-8"
        aria-busy="true"
        aria-label="Loading"
      >
        <div className="space-y-2 border-b border-border pb-6">
          <Skeleton className="h-7 w-48 rounded-sm bg-card" />
          <Skeleton className="h-4 w-72 max-w-full rounded-sm bg-card" />
        </div>
        <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
          {[0, 1, 2, 3].map((i) => (
            <Skeleton key={i} className="h-24 w-full rounded-sm bg-card" />
          ))}
        </div>
      </div>
    );
  }

  if (!me && error) {
    return (
      <div className="flex min-h-screen w-full items-start bg-background px-6 py-10 sm:px-8">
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
              className={cn(buttonVariants({ variant: "ghost", size: "sm" }))}
            >
              Back to sign in
            </Link>
          </div>
        </div>
      </div>
    );
  }

  if (!me) {
    return null;
  }

  const safeAvatarUrl = safeExternalUrl(me.user.avatarUrl);
  const busy = logoutMutation.isPending;

  const isNavActive = (item: StaffNavItem) => {
    if (item.exact) return pathname === item.href;
    return pathname === item.href || pathname.startsWith(`${item.href}/`);
  };

  const openSignOut = () => {
    logoutMutation.reset();
    setConfirmSignOut(true);
  };
  const brand = (
    <Link href={homeHref} className="inline-flex items-center gap-3">
      <Image
        src="/rectangle-logo.png"
        alt="Defy ’27"
        width={112}
        height={24}
        preload
        className="h-auto w-28"
      />
      <span className="text-xs text-muted-foreground">{badgeLabel}</span>
    </Link>
  );
  return (
    <div className="staff" data-view={pathname.split("/")[2] || "overview"}>
      <aside className="staff-sidebar">
        <div className="px-2">{brand}</div>
        <nav aria-label={navLabel} className="mt-10 space-y-1">
          {navItems.map((item) => (
            <Link
              key={item.href}
              href={item.href}
              aria-current={isNavActive(item) ? "page" : undefined}
            >
              <item.icon
                className="size-[1.125rem]"
                strokeWidth={1.6}
                aria-hidden="true"
              />
              {item.label}
            </Link>
          ))}
        </nav>
        <div className="mt-auto space-y-4 pt-10">
          <Link
            href={homeHref + "/profile"}
            className="flex min-w-0 items-center gap-3 px-1"
          >
            {safeAvatarUrl && failedAvatarUrl !== safeAvatarUrl ? (
              /* eslint-disable-next-line @next/next/no-img-element */
              <img
                src={safeAvatarUrl}
                alt={me.user.displayName}
                referrerPolicy="no-referrer"
                onError={() => setFailedAvatarUrl(safeAvatarUrl)}
                className="size-9 shrink-0 rounded-full border border-border object-cover"
              />
            ) : (
              <div className="flex size-9 shrink-0 items-center justify-center rounded-full border border-border bg-secondary font-mono text-xs font-medium text-primary">
                {getInitials(me.user.displayName)}
              </div>
            )}
            <div className="min-w-0">
              <p className="truncate text-xs font-medium text-foreground">
                {me.user.displayName}
              </p>
              <p className="truncate text-xs text-muted-foreground">
                {me.user.email}
              </p>
            </div>
          </Link>
          <Button
            variant="ghost"
            className="w-full justify-start text-muted-foreground"
            disabled={busy}
            aria-busy={busy}
            onClick={openSignOut}
          >
            {busy ? (
              <Loader2 className="size-4 animate-spin" />
            ) : (
              <LogOut className="size-4" />
            )}
            Sign out
          </Button>
        </div>
      </aside>
      <div className="min-w-0">
        <header className="staff-mobile">
          {brand}
          <DropdownMenu>
            <DropdownMenuTrigger
              render={
                <Button variant="outline" size="icon" aria-label={navLabel} />
              }
            >
              <Menu />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="staff-menu w-60">
              {navItems.map((item) => (
                <DropdownMenuItem
                  key={item.href}
                  render={
                    <Link
                      href={item.href}
                      aria-current={isNavActive(item) ? "page" : undefined}
                    />
                  }
                >
                  <item.icon />
                  {item.label}
                </DropdownMenuItem>
              ))}
              <DropdownMenuItem disabled={busy} onClick={openSignOut}>
                {busy ? <Loader2 className="animate-spin" /> : <LogOut />}Sign
                out
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </header>
        <div className="staff-content">{children}</div>
      </div>
      <SignOutDialog
        open={confirmSignOut}
        onOpenChange={setConfirmSignOut}
        isPending={busy}
        error={logoutMutation.error?.message}
        onConfirm={() => logoutMutation.mutate()}
      />
    </div>
  );
}

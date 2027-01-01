"use client";

import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { ArrowRight } from "lucide-react";

import { buttonVariants } from "@/components/ui/button";
import { useMe } from "@/hooks/queries/use-me";
import { cn } from "@/lib/utils";
import { roleDashboardPath } from "@/types/api/common";

interface PublicNavItem {
  href: string;
  label: string;
}

const PUBLIC_NAV: PublicNavItem[] = [
  { href: "/showcase", label: "Showcase" },
  { href: "/tracks", label: "Tracks" },
  { href: "/sponsors", label: "Sponsors" },
];

export function PublicShell({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  const { data: me, isPending: mePending } = useMe();

  const isNavActive = (href: string) =>
    pathname === href || pathname.startsWith(`${href}/`);

  return (
    <div className="flex min-h-screen flex-col bg-background text-foreground">
      <header className="sticky top-0 z-20 border-b border-border bg-background">
        <div className="flex h-14 w-full items-center justify-between gap-4 px-6 sm:px-8">
          <div className="flex items-center gap-8">
            <Link
              href="/"
              className="flex shrink-0 items-center transition-opacity hover:opacity-85"
            >
              <Image
                src="/rectangle-logo.png"
                alt="Defy '27"
                width={112}
                height={24}
                preload
                className="h-6 w-auto object-contain"
              />
            </Link>

            <nav
              aria-label="Primary navigation"
              className="hidden items-center gap-1 md:flex"
            >
              {PUBLIC_NAV.map((item) => {
                const active = isNavActive(item.href);
                return (
                  <Link
                    key={item.href}
                    href={item.href}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "rounded-sm px-3 py-1.5 text-sm transition-colors",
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
          </div>

          <div className="flex shrink-0 items-center gap-2">
            {mePending ? (
              <div className="h-8 w-20" aria-hidden="true" />
            ) : me ? (
              <Link
                href={roleDashboardPath(me.role)}
                className={cn(buttonVariants({ size: "sm" }))}
              >
                <span>Open portal</span>
                <ArrowRight
                  className="size-3.5"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              </Link>
            ) : (
              <Link
                href="/login"
                className={cn(
                  buttonVariants({ variant: "outline", size: "sm" }),
                )}
              >
                <span>Sign in</span>
              </Link>
            )}
          </div>
        </div>

        <nav
          aria-label="Mobile primary navigation"
          className="flex gap-1 overflow-x-auto border-t border-border px-4 py-2 md:hidden"
        >
          {PUBLIC_NAV.map((item) => {
            const active = isNavActive(item.href);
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
      </header>

      <div className="min-w-0 flex-1">{children}</div>

      <footer className="border-t border-border">
        <div className="flex w-full flex-wrap items-center justify-between gap-4 px-6 py-5 text-xs text-muted-foreground sm:px-8">
          <div className="flex items-center gap-2">
            <span className="size-1.5 bg-primary" aria-hidden="true" />
            <span>Defy &apos;27 Project Submissions</span>
          </div>
          <div className="flex flex-wrap items-center gap-5">
            <Link
              href="/showcase"
              className="transition-colors hover:text-foreground"
            >
              Showcase
            </Link>
            <Link
              href="/tracks"
              className="transition-colors hover:text-foreground"
            >
              Tracks
            </Link>
            <Link
              href="/sponsors"
              className="transition-colors hover:text-foreground"
            >
              Sponsors
            </Link>
            <Link
              href={me ? roleDashboardPath(me.role) : "/login"}
              className="transition-colors hover:text-foreground"
            >
              {me ? "Open portal" : "Sign in"}
            </Link>
          </div>
        </div>
      </footer>
    </div>
  );
}

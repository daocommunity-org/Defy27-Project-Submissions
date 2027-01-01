"use client";

import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { Skeleton } from "@/components/ui/skeleton";
import { useMe } from "@/hooks/queries/use-me";
import { roleDashboardPath } from "@/types/api/common";

const PUBLIC_NAV = [
  { href: "/", label: "Home" },
  { href: "/showcase", label: "Showcase" },
  { href: "/tracks", label: "Tracks" },
  { href: "/sponsors", label: "Sponsors" },
];

export function PublicShell({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  const { data: me, isPending: mePending } = useMe();
  const destination = me ? roleDashboardPath(me.role) : "/login";
  const label = me ? "Open portal" : "Sign in";

  return (
    <div
      className="defy-theme public-site flex min-h-svh flex-col"
      data-section={pathname.split("/")[1]}
    >
      <header className="public-width site-mast">
        <Link href="/" className="w-fit transition-opacity hover:opacity-80">
          <Image
            src="/rectangle-logo.png"
            alt="Defy ’27"
            width={144}
            height={31}
            preload
            className="h-auto w-28 lg:w-36"
          />
        </Link>
        <nav aria-label="Primary" className="glass-surface site-nav">
          {PUBLIC_NAV.map(({ href, label }) => (
            <Link
              key={href}
              href={href}
              aria-current={
                pathname === href || pathname.startsWith(href + "/")
                  ? "page"
                  : undefined
              }
            >
              {label}
            </Link>
          ))}
        </nav>
        {mePending ? (
          <Skeleton
            className="h-11 w-24 justify-self-end"
            aria-label="Checking account"
            aria-busy="true"
          />
        ) : (
          <Link
            href={destination}
            className="public-action action-white justify-self-end"
          >
            {label}
          </Link>
        )}
      </header>
      <div className="min-w-0 flex-1">{children}</div>
      <footer className="public-width flex flex-wrap items-center justify-between gap-5 py-10 text-sm text-muted-foreground">
        <span>© 2027 Defy</span>
        <div className="flex flex-wrap items-center gap-x-6 gap-y-3">
          {PUBLIC_NAV.slice(1).map(({ href, label }) => (
            <Link
              key={href}
              href={href}
              className="transition-colors hover:text-primary"
            >
              {label}
            </Link>
          ))}
        </div>
      </footer>
    </div>
  );
}

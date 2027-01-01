"use client";

import { useState, type ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { Loader2, LogOut } from "lucide-react";
import { SignOutDialog } from "@/components/auth/sign-out-dialog";
import { getInitials, safeExternalUrl } from "@/lib/url";
import "./workspace.css";

const navigation = {
  participant: [
    ["", "Overview"],
    ["/team", "Team"],
    ["/project", "Project"],
    ["/profile", "Profile"],
  ],
  sponsor: [
    ["", "Overview"],
    ["/projects", "Projects"],
    ["/profile", "Profile"],
  ],
};

interface WorkspaceFrameProps {
  portal: keyof typeof navigation;
  user: { displayName: string; email: string; avatarUrl: string | null };
  onSignOut: () => void;
  onResetSignOut?: () => void;
  signingOut: boolean;
  signOutError?: string;
  children: ReactNode;
}

export function WorkspaceFrame({
  portal,
  user,
  onSignOut,
  onResetSignOut,
  signingOut,
  signOutError,
  children,
}: WorkspaceFrameProps) {
  const pathname = usePathname();
  const root = "/" + portal;
  const [failedAvatar, setFailedAvatar] = useState<string | null>(null);
  const [confirmSignOut, setConfirmSignOut] = useState(false);
  const avatar = safeExternalUrl(user.avatarUrl);

  return (
    <div
      className="defy-theme workspace"
      data-portal={portal}
      data-view={pathname.split("/")[2] || "overview"}
    >
      <header className="site-mast public-width">
        <Link href={root} className="w-fit transition-opacity hover:opacity-80">
          <Image
            src="/rectangle-logo.png"
            alt="Defy ’27"
            width={144}
            height={31}
            preload
            className="h-auto w-28 lg:w-36"
          />
        </Link>
        <nav aria-label="Workspace" className="site-nav glass-surface">
          {navigation[portal].map(([path, label]) => {
            const href = root + path;
            const active =
              pathname === href ||
              (path !== "" && pathname.startsWith(href + "/"));
            return (
              <Link
                key={path}
                href={href}
                aria-current={active ? "page" : undefined}
              >
                {label}
              </Link>
            );
          })}
        </nav>
        <div className="flex items-center justify-self-end gap-3">
          <Link
            href={root + "/profile"}
            aria-label={`Profile for ${user.displayName}`}
            className="flex min-w-0 items-center gap-3 rounded-full hover:text-primary"
          >
            <span className="hidden min-w-0 text-right xl:block">
              <span className="block max-w-40 truncate text-sm font-medium">
                {user.displayName}
              </span>
              <span className="block max-w-40 truncate text-xs text-muted-foreground">
                {user.email}
              </span>
            </span>
            {avatar && failedAvatar !== avatar ? (
              /* eslint-disable-next-line @next/next/no-img-element */
              <img
                src={avatar}
                alt=""
                referrerPolicy="no-referrer"
                onError={() => setFailedAvatar(avatar)}
                className="size-10 rounded-full object-cover"
              />
            ) : (
              <span className="grid size-10 place-items-center rounded-full bg-secondary text-sm font-medium text-primary">
                {getInitials(user.displayName)}
              </span>
            )}
          </Link>
          <button
            type="button"
            aria-label="Sign out"
            title="Sign out"
            onClick={() => {
              onResetSignOut?.();
              setConfirmSignOut(true);
            }}
            disabled={signingOut}
            aria-busy={signingOut}
            className="glass-surface grid size-10 place-items-center rounded-full text-muted-foreground hover:text-foreground"
          >
            {signingOut ? (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            ) : (
              <LogOut className="size-4" strokeWidth={1.5} aria-hidden="true" />
            )}
          </button>
        </div>
      </header>
      <div className="public-width workspace-body">
        {signOutError && !confirmSignOut && (
          <p role="alert" className="text-sm text-destructive">
            {signOutError}
          </p>
        )}
        {children}
      </div>
      <SignOutDialog
        open={confirmSignOut}
        onOpenChange={setConfirmSignOut}
        isPending={signingOut}
        error={signOutError}
        onConfirm={onSignOut}
      />
    </div>
  );
}

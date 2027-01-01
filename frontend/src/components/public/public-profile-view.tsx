"use client";

import { useState } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ChevronLeft, ExternalLink, Loader2 } from "lucide-react";

import { ExternalLinkChip } from "@/components/projects/external-link-chip";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { usePublicProfile } from "@/hooks/queries/use-public-profile";
import { getInitials, safeExternalUrl } from "@/lib/url";
import { roleLabel } from "@/types/api/common";

export function PublicProfileView({ userId }: { userId: string }) {
  const profileQuery = usePublicProfile(userId);
  const eventQuery = useEvent();
  const [failedImages, setFailedImages] = useState<Set<string>>(
    () => new Set(),
  );

  if (
    !profileQuery.isFetching &&
    (profileQuery.error?.status === 404 || profileQuery.error?.status === 400)
  ) {
    notFound();
  }

  const markImageFailed = (url: string) => {
    setFailedImages((prev) => {
      if (prev.has(url)) return prev;
      const next = new Set(prev);
      next.add(url);
      return next;
    });
  };

  const profile = profileQuery.data;
  const safeAvatar = safeExternalUrl(profile?.avatarUrl);
  const safeSponsorLogo = safeExternalUrl(profile?.sponsor?.logoUrl);
  const safeSponsorWebsite = safeExternalUrl(profile?.sponsor?.websiteUrl);

  return (
    <div>
      <div className="public-width pt-10 sm:pt-16">
        <Link
          href={eventQuery.data?.showcaseOpen ? "/showcase" : "/"}
          className="inline-flex items-center gap-1 py-1 text-sm font-semibold text-muted-foreground transition-colors hover:text-primary"
        >
          <ChevronLeft
            className="size-4"
            strokeWidth={1.5}
            aria-hidden="true"
          />
          <span>
            {eventQuery.data?.showcaseOpen
              ? "Back to showcase"
              : "Back to home"}
          </span>
        </Link>
      </div>
      <main className="public-width pt-9 pb-16">
        {profileQuery.isPending && (
          <div
            className="flex items-center gap-5"
            aria-busy="true"
            aria-label="Loading profile"
          >
            <Skeleton className="size-32 rounded-full bg-card" />
            <div className="space-y-2">
              <Skeleton className="h-6 w-36 rounded-sm bg-card" />
              <Skeleton className="h-4 w-32 rounded-sm bg-card" />
            </div>
          </div>
        )}

        {!profileQuery.isPending &&
          profileQuery.error &&
          profileQuery.error.status !== 404 &&
          profileQuery.error.status !== 400 && (
            <div
              role="alert"
              className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
            >
              <p className="text-sm text-destructive">
                {profileQuery.error.message}
              </p>
              <Button
                variant="outline"
                disabled={profileQuery.isFetching}
                aria-busy={profileQuery.isFetching}
                onClick={() => void profileQuery.refetch()}
              >
                {profileQuery.isFetching && (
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

        {profile && (
          <div className="public-panel glass-surface grid gap-10 lg:grid-cols-12">
            <section className="flex flex-col gap-6 sm:flex-row sm:items-center lg:col-span-8">
              {safeAvatar && !failedImages.has(safeAvatar) ? (
                /* eslint-disable-next-line @next/next/no-img-element */
                <img
                  src={safeAvatar}
                  alt={profile.displayName}
                  referrerPolicy="no-referrer"
                  onError={() => markImageFailed(safeAvatar)}
                  className="size-32 shrink-0 rounded-full border border-border object-cover"
                />
              ) : (
                <div className="flex size-32 shrink-0 items-center justify-center rounded-full border border-border bg-secondary font-mono text-3xl tracking-tight font-medium text-primary">
                  {getInitials(profile.displayName)}
                </div>
              )}

              <div className="min-w-0 space-y-4">
                <div className="space-y-1">
                  <h1 className="text-[clamp(2.25rem,4vw,4rem)] leading-[1.08] font-medium tracking-[-0.045em]">
                    {profile.displayName}
                  </h1>
                  <p className="text-base text-primary">
                    {roleLabel(profile.role)}
                  </p>
                </div>

                {profile.githubUrl || profile.linkedinUrl ? (
                  <div className="flex flex-wrap gap-2">
                    <ExternalLinkChip href={profile.githubUrl} label="GitHub" />
                    <ExternalLinkChip
                      href={profile.linkedinUrl}
                      label="LinkedIn"
                    />
                  </div>
                ) : (
                  <p className="text-xs text-muted-foreground">
                    No public links added
                  </p>
                )}
              </div>
            </section>

            {profile.sponsor && (
              <section
                aria-labelledby="public-sponsor-heading"
                className="space-y-3  lg:col-span-4  lg:pl-8 lg:pt-0"
              >
                <h2
                  id="public-sponsor-heading"
                  className="text-sm font-medium text-foreground"
                >
                  Sponsor organization
                </h2>
                <div className="flex items-center gap-3 pt-1">
                  {safeSponsorLogo && !failedImages.has(safeSponsorLogo) && (
                    /* eslint-disable-next-line @next/next/no-img-element */
                    <img
                      src={safeSponsorLogo}
                      alt={profile.sponsor.name}
                      referrerPolicy="no-referrer"
                      onError={() => markImageFailed(safeSponsorLogo)}
                      className="size-10 shrink-0 rounded-xl border border-border object-cover"
                    />
                  )}
                  <div className="min-w-0 space-y-0.5">
                    <Link
                      href={`/sponsors/${encodeURIComponent(profile.sponsor.id)}`}
                      className="block truncate text-sm font-medium text-foreground transition-colors hover:text-primary"
                    >
                      {profile.sponsor.name}
                    </Link>
                    {safeSponsorWebsite && (
                      <a
                        href={safeSponsorWebsite}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="inline-flex items-center gap-1 text-xs text-primary hover:underline"
                      >
                        <span>Website</span>
                        <ExternalLink
                          className="size-3"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                      </a>
                    )}
                  </div>
                </div>
              </section>
            )}
          </div>
        )}
      </main>
    </div>
  );
}

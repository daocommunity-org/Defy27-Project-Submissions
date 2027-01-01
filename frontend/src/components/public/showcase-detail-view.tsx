"use client";

import { useState } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ChevronLeft, Award, ExternalLink, Loader2, Lock } from "lucide-react";

import { PublicHeading } from "./public-heading";
import { ExternalLinkChip } from "@/components/projects/external-link-chip";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useShowcaseProject } from "@/hooks/queries/use-showcase";
import { formatEventDate } from "@/lib/event-format";
import { getInitials, safeExternalUrl } from "@/lib/url";
import type { TechStackDto } from "@/types/api/projects";

const TECH_BUCKETS: { key: keyof TechStackDto; label: string }[] = [
  { key: "languages", label: "Languages" },
  { key: "frameworks", label: "Frameworks" },
  { key: "web3Tech", label: "Web3" },
  { key: "aiAndMl", label: "AI & ML" },
  { key: "databasesAndInfra", label: "Databases & infra" },
  { key: "otherTools", label: "Other tools" },
];

export function ShowcaseDetailView({ slug }: { slug: string }) {
  const projectQuery = useShowcaseProject(slug);
  const [failedImages, setFailedImages] = useState<Set<string>>(
    () => new Set(),
  );

  if (
    !projectQuery.isFetching &&
    (projectQuery.error?.status === 404 || projectQuery.error?.status === 400)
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

  const project = projectQuery.data;
  const safeLogo = safeExternalUrl(project?.logoUrl);
  const safeCover = safeExternalUrl(project?.coverImageUrl);
  const visibleCover =
    safeCover && !failedImages.has(safeCover) ? safeCover : null;
  const visibleGallery = (project?.galleryImages ?? []).flatMap((img, idx) => {
    const safeUrl = safeExternalUrl(img.url);
    if (!safeUrl || failedImages.has(safeUrl)) return [];
    return [{ safeUrl, caption: img.caption, key: `${safeUrl}-${idx}` }];
  });
  const populatedTechBuckets = project
    ? TECH_BUCKETS.filter((bucket) => project.techStack[bucket.key].length > 0)
    : [];

  return (
    <div>
      <PublicHeading
        pending={projectQuery.isPending}
        title={project?.name?.trim() || "Project detail"}
        description={
          project ? `By ${project.teamName}` : "Public showcase project"
        }
        actions={
          <Link
            href="/showcase"
            className="inline-flex items-center gap-1 py-1 text-sm font-semibold text-muted-foreground transition-colors hover:text-primary"
          >
            <ChevronLeft
              className="size-4"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <span>Back to showcase</span>
          </Link>
        }
      />

      <main className="public-width space-y-14 pt-10 pb-20">
        {projectQuery.isPending && (
          <div
            className="space-y-6"
            aria-busy="true"
            aria-label="Loading project"
          >
            <Skeleton className="h-24 w-full rounded-sm bg-card" />
            <Skeleton className="h-56 w-full rounded-sm bg-card" />
          </div>
        )}

        {!projectQuery.isPending && projectQuery.error?.status === 403 && (
          <div className="max-w-lg space-y-3 ">
            <div className="inline-flex items-center gap-2 text-sm text-muted-foreground">
              <Lock className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
              <span>Showcase locked</span>
            </div>
            <p className="text-sm text-muted-foreground">
              {projectQuery.error.message ||
                "The public showcase has not opened yet."}
            </p>
          </div>
        )}

        {!projectQuery.isPending &&
          projectQuery.error &&
          projectQuery.error.status !== 404 &&
          projectQuery.error.status !== 403 &&
          projectQuery.error.status !== 400 && (
            <div
              role="alert"
              className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
            >
              <p className="text-sm text-destructive">
                {projectQuery.error.message}
              </p>
              <Button
                variant="outline"
                disabled={projectQuery.isFetching}
                aria-busy={projectQuery.isFetching}
                onClick={() => void projectQuery.refetch()}
              >
                {projectQuery.isFetching && (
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

        {project && (
          <>
            <section className="flex flex-col gap-6">
              <div className="flex min-w-0 items-start gap-4">
                {safeLogo && !failedImages.has(safeLogo) && (
                  /* eslint-disable-next-line @next/next/no-img-element */
                  <img
                    src={safeLogo}
                    alt={project.name ?? "Project logo"}
                    referrerPolicy="no-referrer"
                    onError={() => markImageFailed(safeLogo)}
                    className="size-16 shrink-0 rounded-xl border border-border object-cover"
                  />
                )}
                <div className="min-w-0 space-y-2">
                  <div className="flex flex-wrap items-center gap-3 text-sm text-muted-foreground">
                    {project.mainTrack && (
                      <Link
                        href={`/tracks/${encodeURIComponent(project.mainTrack.id)}`}
                        className="text-primary hover:underline"
                      >
                        {project.mainTrack.name}
                      </Link>
                    )}
                    {project.submittedAt && (
                      <span className="tabular-nums">
                        Submitted {formatEventDate(project.submittedAt)}
                      </span>
                    )}
                  </div>
                  {project.tagline && (
                    <p className="max-w-3xl text-xl leading-relaxed text-foreground">
                      {project.tagline}
                    </p>
                  )}
                  <div className="flex flex-wrap gap-2 pt-1">
                    <ExternalLinkChip
                      href={project.sourceCodeUrl}
                      label="Source code"
                    />
                    <ExternalLinkChip
                      href={project.liveDemoUrl}
                      label="Live demo"
                    />
                    <ExternalLinkChip
                      href={project.pitchDeckUrl}
                      label="Pitch deck"
                    />
                    <ExternalLinkChip
                      href={project.demoVideoUrl}
                      label="Demo video"
                    />
                  </div>
                </div>
              </div>
            </section>

            {project.awards.length > 0 && (
              <section className="public-panel glass-surface space-y-3">
                <h2 className="text-2xl tracking-tight text-foreground">
                  Awards
                </h2>
                <div className="divide-y divide-border border-t border-border">
                  {project.awards.map((award) => (
                    <div
                      key={award.awardId}
                      className="flex flex-wrap items-center gap-2.5 py-3 text-sm"
                    >
                      <Award
                        className="size-4 text-primary"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                      <span className="font-medium text-foreground">
                        {award.prizeName}
                      </span>
                      <span className="text-sm text-primary">
                        {award.prize}
                      </span>
                      <Link
                        href={`/tracks/${encodeURIComponent(award.trackId)}`}
                        className="text-xs text-muted-foreground hover:text-primary"
                      >
                        {award.trackName}
                      </Link>
                    </div>
                  ))}
                </div>
              </section>
            )}

            <section className="grid gap-10 lg:grid-cols-2 lg:gap-16">
              <div className="space-y-2">
                <h2 className="text-2xl tracking-tight text-foreground">
                  Description
                </h2>
                <p className="whitespace-pre-wrap max-w-[68ch] text-base leading-7 text-foreground/75">
                  {project.description?.trim() || "Not provided"}
                </p>
              </div>
              <div className="space-y-2">
                <h2 className="text-2xl tracking-tight text-foreground">
                  How it was built
                </h2>
                <p className="whitespace-pre-wrap max-w-[68ch] text-base leading-7 text-foreground/75">
                  {project.howItsMade?.trim() || "Not provided"}
                </p>
              </div>
            </section>

            {(visibleCover || visibleGallery.length > 0) && (
              <section className="space-y-4 ">
                <h2 className="text-2xl tracking-tight text-foreground">
                  Media
                </h2>
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                  {visibleCover && (
                    <figure className="space-y-1.5">
                      {/* eslint-disable-next-line @next/next/no-img-element */}
                      <img
                        src={visibleCover}
                        alt="Cover"
                        referrerPolicy="no-referrer"
                        onError={() => markImageFailed(visibleCover)}
                        className="aspect-video w-full rounded-xl border border-border object-cover"
                      />
                      <figcaption className="text-xs text-muted-foreground">
                        Cover image
                      </figcaption>
                    </figure>
                  )}
                  {visibleGallery.map((img, idx) => (
                    <figure key={img.key} className="space-y-1.5">
                      {/* eslint-disable-next-line @next/next/no-img-element */}
                      <img
                        src={img.safeUrl}
                        alt={img.caption ?? `Screenshot ${idx + 1}`}
                        referrerPolicy="no-referrer"
                        onError={() => markImageFailed(img.safeUrl)}
                        className="aspect-video w-full rounded-xl border border-border object-cover"
                      />
                      {img.caption && (
                        <figcaption className="text-xs text-muted-foreground">
                          {img.caption}
                        </figcaption>
                      )}
                    </figure>
                  ))}
                </div>
              </section>
            )}

            <section className="grid gap-10 lg:grid-cols-2 lg:gap-16">
              <div className="space-y-4">
                <h2 className="text-2xl tracking-tight text-foreground">
                  Tech stack
                </h2>
                {populatedTechBuckets.length === 0 ? (
                  <p className="text-xs text-muted-foreground">
                    No technologies listed
                  </p>
                ) : (
                  <dl className="divide-y divide-border border-t border-border text-xs">
                    {populatedTechBuckets.map((bucket) => (
                      <div
                        key={bucket.key}
                        className="grid sm:grid-cols-[140px_minmax(0,1fr)] gap-4 py-2.5"
                      >
                        <dt className="text-muted-foreground">
                          {bucket.label}
                        </dt>
                        <dd className="text-foreground">
                          {project.techStack[bucket.key].join(", ")}
                        </dd>
                      </div>
                    ))}
                  </dl>
                )}
              </div>

              <div className="space-y-4">
                <h2 className="text-2xl tracking-tight text-foreground">
                  Chains &amp; deployments
                </h2>
                {project.chains.length > 0 && (
                  <p className="text-sm text-foreground">
                    {project.chains.join(" · ")}
                  </p>
                )}
                {project.deployments.length > 0 ? (
                  <div className="border-t border-border">
                    {project.deployments.map((dep, idx) => {
                      const safeExplorer = safeExternalUrl(dep.explorerUrl);
                      return (
                        <div
                          key={`${dep.chain}-${dep.network}-${dep.contractAddress}-${idx}`}
                          className="flex flex-col gap-1 border-b border-border py-2.5 text-xs"
                        >
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <span className="font-medium text-foreground">
                              {dep.contractName}
                            </span>
                            <span className="font-mono text-muted-foreground">
                              {dep.chain} · {dep.network}
                            </span>
                          </div>
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <span className="break-all font-mono text-muted-foreground">
                              {dep.contractAddress}
                            </span>
                            {safeExplorer && (
                              <a
                                href={safeExplorer}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="inline-flex items-center gap-1 text-primary hover:underline"
                              >
                                <span>Explorer</span>
                                <ExternalLink
                                  className="size-3"
                                  strokeWidth={1.5}
                                  aria-hidden="true"
                                />
                              </a>
                            )}
                          </div>
                        </div>
                      );
                    })}
                  </div>
                ) : (
                  <p className="text-xs text-muted-foreground">
                    No contract deployments listed
                  </p>
                )}
              </div>
            </section>

            <section className="space-y-3">
              <h2 className="text-2xl tracking-tight text-foreground">Team</h2>
              <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                {project.members.map((member) => {
                  const safeAvatar = safeExternalUrl(member.avatarUrl);
                  const safeGithub = safeExternalUrl(member.githubUrl);
                  const safeLinkedin = safeExternalUrl(member.linkedinUrl);
                  return (
                    <div
                      key={member.userId}
                      className="glass-surface flex items-center justify-between gap-3 rounded-2xl p-4 text-sm"
                    >
                      <Link
                        href={`/users/${encodeURIComponent(member.userId)}`}
                        className="flex min-w-0 items-center gap-2.5 text-foreground transition-colors hover:text-primary"
                      >
                        {safeAvatar && !failedImages.has(safeAvatar) ? (
                          /* eslint-disable-next-line @next/next/no-img-element */
                          <img
                            src={safeAvatar}
                            alt={member.displayName}
                            referrerPolicy="no-referrer"
                            onError={() => markImageFailed(safeAvatar)}
                            className="size-8 shrink-0 rounded-xl border border-border object-cover"
                          />
                        ) : (
                          <div className="flex size-8 shrink-0 items-center justify-center rounded-full border border-border bg-secondary font-mono text-[11px] font-medium text-primary">
                            {getInitials(member.displayName)}
                          </div>
                        )}
                        <span className="truncate font-medium">
                          {member.displayName}
                          {member.isLeader && (
                            <span className="ml-2 font-mono text-primary">
                              Leader
                            </span>
                          )}
                        </span>
                      </Link>
                      <div className="flex shrink-0 items-center gap-3">
                        {safeGithub && (
                          <a
                            href={safeGithub}
                            target="_blank"
                            rel="noopener noreferrer"
                            aria-label={`${member.displayName} on GitHub`}
                            className="text-muted-foreground transition-colors hover:text-primary"
                          >
                            GitHub
                          </a>
                        )}
                        {safeLinkedin && (
                          <a
                            href={safeLinkedin}
                            target="_blank"
                            rel="noopener noreferrer"
                            aria-label={`${member.displayName} on LinkedIn`}
                            className="text-muted-foreground transition-colors hover:text-primary"
                          >
                            LinkedIn
                          </a>
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            </section>
          </>
        )}
      </main>
    </div>
  );
}

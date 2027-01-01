"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { notFound, useRouter } from "next/navigation";
import { ArrowLeft, Award, ExternalLink, Loader2 } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useSponsorProject } from "@/hooks/queries/use-sponsor-projects";
import { formatEventDate } from "@/lib/event-format";
import { getInitials, safeExternalUrl } from "@/lib/url";
import type { TechStackDto } from "@/types/api/projects";

function ExternalLinkChip({
  href,
  label,
}: {
  href: string | null | undefined;
  label: string;
}) {
  const safe = safeExternalUrl(href);
  if (!safe) return null;
  return (
    <a
      href={safe}
      target="_blank"
      rel="noopener noreferrer"
      className="inline-flex h-8 items-center gap-1.5 rounded-sm border border-border bg-card px-3 text-xs text-foreground transition-colors hover:border-primary/60 hover:text-primary"
    >
      <span>{label}</span>
      <ExternalLink className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
    </a>
  );
}

const TECH_BUCKETS: { key: keyof TechStackDto; label: string }[] = [
  { key: "languages", label: "Languages" },
  { key: "frameworks", label: "Frameworks" },
  { key: "web3Tech", label: "Web3" },
  { key: "aiAndMl", label: "AI & ML" },
  { key: "databasesAndInfra", label: "Databases & infra" },
  { key: "otherTools", label: "Other tools" },
];

export function SponsorProjectDetailView({ projectId }: { projectId: string }) {
  const router = useRouter();
  const projectQuery = useSponsorProject(projectId);
  const [failedImages, setFailedImages] = useState<Set<string>>(() => new Set());

  useEffect(() => {
    if (projectQuery.error?.status === 401) {
      router.replace("/login");
    }
  }, [projectQuery.error?.status, router]);

  if (
    projectQuery.error?.status === 404 ||
    projectQuery.error?.status === 403 ||
    projectQuery.error?.status === 400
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
  const populatedTechBuckets = project
    ? TECH_BUCKETS.filter((bucket) => project.techStack[bucket.key].length > 0)
    : [];

  return (
    <div>
      <PageHeader
        index="02"
        title={project?.name?.trim() || "Project detail"}
        description={
          project ? `Team: ${project.teamName}` : "Inspect submitted project"
        }
        actions={
          <Link
            href="/sponsor/projects"
            className="inline-flex h-9 items-center gap-1.5 rounded-sm border border-border bg-card px-3 text-xs font-medium text-foreground transition-colors hover:border-foreground/40"
          >
            <ArrowLeft className="size-4" strokeWidth={1.5} aria-hidden="true" />
            <span>Back to projects</span>
          </Link>
        }
      />

      <main className="w-full space-y-10 px-6 py-8 sm:px-8">
        {projectQuery.isPending && (
          <div className="space-y-6" aria-busy="true" aria-label="Loading project">
            <Skeleton className="h-24 w-full rounded-sm bg-card" />
            <Skeleton className="h-56 w-full rounded-sm bg-card" />
          </div>
        )}

        {!projectQuery.isPending &&
          projectQuery.error &&
          projectQuery.error.status !== 404 &&
          projectQuery.error.status !== 403 &&
          projectQuery.error.status !== 401 &&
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
            <section className="flex flex-col gap-6 border-b border-border pb-8 lg:flex-row lg:items-start lg:justify-between">
              <div className="flex min-w-0 items-start gap-4">
                {safeLogo && !failedImages.has(safeLogo) && (
                  /* eslint-disable-next-line @next/next/no-img-element */
                  <img
                    src={safeLogo}
                    alt={project.name ?? "Project logo"}
                    referrerPolicy="no-referrer"
                    onError={() => markImageFailed(safeLogo)}
                    className="size-16 shrink-0 rounded-sm border border-border object-cover"
                  />
                )}
                <div className="min-w-0 space-y-2">
                  <div className="flex flex-wrap items-center gap-3">
                    {project.appliedToUs && (
                      <span className="font-mono text-xs font-medium text-primary">
                        Applied to your track
                      </span>
                    )}
                    {project.mainTrack && (
                      <span className="font-mono text-xs text-muted-foreground">
                        {project.mainTrack.name}
                      </span>
                    )}
                    {project.submittedAt && (
                      <span className="font-mono text-xs text-muted-foreground tabular-nums">
                        Submitted {formatEventDate(project.submittedAt)}
                      </span>
                    )}
                  </div>
                  {project.tagline && (
                    <p className="text-sm text-foreground">{project.tagline}</p>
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

            <section className="space-y-4 border-b border-border pb-8">
              <h2 className="text-sm font-medium text-foreground">
                Your track applications &amp; feedback
              </h2>
              {project.mySponsorApplications.length === 0 ? (
                <p className="text-xs text-muted-foreground">
                  This team did not apply to your organization&apos;s tracks
                </p>
              ) : (
                <div className="divide-y divide-border border-y border-border">
                  {project.mySponsorApplications.map((app) => (
                    <div key={app.id} className="space-y-3 py-5">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <h3 className="text-sm font-medium text-foreground">
                          {app.trackName}
                        </h3>
                        {app.feedbackRating !== null && (
                          <span className="font-mono text-xs text-primary tabular-nums">
                            Rating {app.feedbackRating} / 10
                          </span>
                        )}
                      </div>
                      {app.integrationExplanation && (
                        <div className="space-y-1">
                          <p className="text-xs font-medium text-foreground">
                            Integration
                          </p>
                          <p className="whitespace-pre-wrap text-sm leading-relaxed text-muted-foreground">
                            {app.integrationExplanation}
                          </p>
                        </div>
                      )}
                      {app.codeReferenceUrls.length > 0 && (
                        <div className="flex flex-wrap gap-2">
                          {app.codeReferenceUrls.map((url, idx) => (
                            <ExternalLinkChip
                              key={`${app.id}-ref-${url}-${idx}`}
                              href={url}
                              label={`Code reference ${idx + 1}`}
                            />
                          ))}
                        </div>
                      )}
                      {app.feedbackComment && (
                        <div className="space-y-1">
                          <p className="text-xs font-medium text-foreground">
                            Feedback &amp; suggestions
                          </p>
                          <p className="whitespace-pre-wrap text-sm text-muted-foreground">
                            {app.feedbackComment}
                          </p>
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </section>

            <section className="grid gap-8 border-b border-border pb-8 lg:grid-cols-2">
              <div className="space-y-2">
                <h2 className="text-sm font-medium text-foreground">
                  Description
                </h2>
                <p className="whitespace-pre-wrap text-sm leading-relaxed text-muted-foreground">
                  {project.description?.trim() || "Not provided"}
                </p>
              </div>
              <div className="space-y-2">
                <h2 className="text-sm font-medium text-foreground">
                  How it was built
                </h2>
                <p className="whitespace-pre-wrap text-sm leading-relaxed text-muted-foreground">
                  {project.howItsMade?.trim() || "Not provided"}
                </p>
              </div>
            </section>

            {(safeCover || project.galleryImages.length > 0) && (
              <section className="space-y-4 border-b border-border pb-8">
                <h2 className="text-sm font-medium text-foreground">Media</h2>
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                  {safeCover && !failedImages.has(safeCover) && (
                    <figure className="space-y-1.5">
                      {/* eslint-disable-next-line @next/next/no-img-element */}
                      <img
                        src={safeCover}
                        alt="Cover"
                        referrerPolicy="no-referrer"
                        onError={() => markImageFailed(safeCover)}
                        className="aspect-video w-full rounded-sm border border-border object-cover"
                      />
                      <figcaption className="text-xs text-muted-foreground">
                        Cover image
                      </figcaption>
                    </figure>
                  )}
                  {project.galleryImages.map((img, idx) => {
                    const safeUrl = safeExternalUrl(img.url);
                    if (!safeUrl || failedImages.has(safeUrl)) return null;
                    return (
                      <figure key={`${safeUrl}-${idx}`} className="space-y-1.5">
                        {/* eslint-disable-next-line @next/next/no-img-element */}
                        <img
                          src={safeUrl}
                          alt={img.caption ?? `Screenshot ${idx + 1}`}
                          referrerPolicy="no-referrer"
                          onError={() => markImageFailed(safeUrl)}
                          className="aspect-video w-full rounded-sm border border-border object-cover"
                        />
                        {img.caption && (
                          <figcaption className="text-xs text-muted-foreground">
                            {img.caption}
                          </figcaption>
                        )}
                      </figure>
                    );
                  })}
                </div>
              </section>
            )}

            <section className="grid gap-8 border-b border-border pb-8 lg:grid-cols-2">
              <div className="space-y-4">
                <h2 className="text-sm font-medium text-foreground">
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
                        className="grid grid-cols-[140px_1fr] gap-4 py-2.5"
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
                <h2 className="text-sm font-medium text-foreground">
                  Chains &amp; deployments
                </h2>
                {project.chains.length > 0 && (
                  <p className="font-mono text-xs text-foreground">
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

            <section className="grid gap-8 lg:grid-cols-2">
              <div className="space-y-3">
                <h2 className="text-sm font-medium text-foreground">
                  Team members
                </h2>
                <div className="border-t border-border">
                  {project.members.map((member) => {
                    const safeAvatar = safeExternalUrl(member.avatarUrl);
                    const safeGithub = safeExternalUrl(member.githubUrl);
                    const safeLinkedin = safeExternalUrl(member.linkedinUrl);
                    return (
                      <div
                        key={member.userId}
                        className="flex flex-wrap items-center justify-between gap-3 border-b border-border py-3 text-xs"
                      >
                        <div className="flex items-center gap-2.5">
                          {safeAvatar && !failedImages.has(safeAvatar) ? (
                            /* eslint-disable-next-line @next/next/no-img-element */
                            <img
                              src={safeAvatar}
                              alt={member.displayName}
                              referrerPolicy="no-referrer"
                              onError={() => markImageFailed(safeAvatar)}
                              className="size-7 shrink-0 rounded-sm border border-border object-cover"
                            />
                          ) : (
                            <div className="flex size-7 shrink-0 items-center justify-center rounded-sm border border-border bg-secondary font-mono text-[11px] font-medium text-primary">
                              {getInitials(member.displayName)}
                            </div>
                          )}
                          <span className="font-medium text-foreground">
                            {member.displayName}
                            {member.isLeader && (
                              <span className="ml-2 font-mono text-primary">
                                Leader
                              </span>
                            )}
                          </span>
                        </div>
                        <div className="flex items-center gap-3">
                          {safeGithub && (
                            <a
                              href={safeGithub}
                              target="_blank"
                              rel="noopener noreferrer"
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
              </div>

              <div className="space-y-3">
                <h2 className="text-sm font-medium text-foreground">Awards</h2>
                {project.awards.length === 0 ? (
                  <p className="border-t border-border pt-3 text-xs text-muted-foreground">
                    No awards assigned
                  </p>
                ) : (
                  <div className="border-t border-border">
                    {project.awards.map((award) => (
                      <div
                        key={award.awardId}
                        className="flex flex-wrap items-center gap-2.5 border-b border-border py-3 text-xs"
                      >
                        <Award
                          className="size-4 text-primary"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                        <span className="font-medium text-foreground">
                          {award.prizeName}
                        </span>
                        <span className="font-mono text-primary">
                          {award.prize}
                        </span>
                        <span className="text-muted-foreground">
                          {award.trackName}
                        </span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </section>
          </>
        )}
      </main>
    </div>
  );
}

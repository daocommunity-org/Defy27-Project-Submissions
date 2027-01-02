"use client";

import Link from "next/link";
import { ChevronLeft, ExternalLink, Eye } from "lucide-react";

import { ProjectAwards } from "@/components/projects/project-awards";
import { ProjectResources } from "@/components/projects/project-resources";
import {
  YouTubeEmbed,
  extractYouTubeVideoId,
} from "@/components/projects/youtube-embed";
import { ShowcaseGallery } from "@/components/public/showcase-gallery";
import { ShowcaseIntro } from "@/components/public/showcase-intro";
import { ShowcasePeople } from "@/components/public/showcase-people";
import styles from "@/components/public/showcase-detail.module.css";
import { MarkdownProse } from "@/components/ui/markdown-prose";
import { Skeleton } from "@/components/ui/skeleton";
import { useMyProject } from "@/hooks/queries/use-my-project";
import { useMyTeam } from "@/hooks/queries/use-my-team";
import { useTracks } from "@/hooks/queries/use-tracks";
import { safeExternalUrl } from "@/lib/url";
import type { TechStackDto } from "@/types/api/projects";
import type { ShowcaseProjectDetailDto } from "@/types/api/public";

const TECH_BUCKETS: { key: keyof TechStackDto; label: string }[] = [
  { key: "languages", label: "Languages" },
  { key: "frameworks", label: "Frameworks" },
  { key: "web3Tech", label: "Web3" },
  { key: "aiAndMl", label: "AI & ML" },
  { key: "databasesAndInfra", label: "Databases & infrastructure" },
  { key: "otherTools", label: "Other tools" },
];

export function SubmittedPreviewView() {
  const projectQuery = useMyProject();
  const teamQuery = useMyTeam();
  const tracksQuery = useTracks("MAIN");

  const isLoading =
    projectQuery.isPending || teamQuery.isPending || tracksQuery.isPending;

  const project = projectQuery.data;
  const team = teamQuery.data;
  const snapshot = project?.submittedSnapshot;

  if (isLoading) {
    return (
      <main className={`public-width ${styles.page}`} aria-busy="true">
        <Skeleton className="h-5 w-36" />
        <div className={styles.intro}>
          <div className="space-y-5">
            <Skeleton className="h-5 w-36" />
            <Skeleton className="h-16 w-4/5" />
            <Skeleton className="h-14 w-full" />
            <Skeleton className="h-10 w-2/3" />
          </div>
          <Skeleton className="aspect-video w-full rounded-2xl" />
        </div>
      </main>
    );
  }

  if (!project || project.status !== "SUBMITTED" || !team) {
    return (
      <main className={`public-width ${styles.page}`}>
        <Link href="/participant/project" className={styles.back}>
          <ChevronLeft aria-hidden className="size-4" />
          Back to project editor
        </Link>
        <div className="space-y-3 py-12">
          <Eye className="size-6 text-primary" aria-hidden />
          <h1 className="text-3xl font-medium">No submitted version yet</h1>
          <p className="text-muted-foreground">
            Submit your project first to preview how it will appear to judges
            and in the public showcase.
          </p>
        </div>
      </main>
    );
  }

  const source = snapshot ?? project;
  const matchedTrack = tracksQuery.data?.items.find(
    (t) => t.id === source.mainTrackId,
  );
  const previewProject: ShowcaseProjectDetailDto = {
    id: project.id,
    slug: source.slug,
    teamName: team.name,
    members: team.members.map((m) => ({
      userId: m.userId,
      displayName: m.displayName,
      avatarUrl: m.avatarUrl,
      githubUrl: m.githubUrl,
      linkedinUrl: m.linkedinUrl,
      isLeader: m.isLeader,
    })),
    name: source.name,
    tagline: source.tagline,
    description: source.description,
    howItsMade: source.howItsMade,
    mainTrack: matchedTrack
      ? {
          id: matchedTrack.id,
          name: matchedTrack.name,
          kind: matchedTrack.kind,
          sponsorId: matchedTrack.sponsor?.id ?? null,
          sponsorName: matchedTrack.sponsor?.name ?? null,
        }
      : null,
    sourceCodeUrl: source.sourceCodeUrl,
    liveDemoUrl: source.liveDemoUrl,
    pitchDeckUrl: source.pitchDeckUrl,
    logoUrl: source.logoUrl,
    coverImageUrl: source.coverImageUrl,
    galleryImages: source.galleryImages,
    demoVideoUrl: source.demoVideoUrl,
    techStack: source.techStack,
    chains: source.chains,
    deployments: source.deployments,
    awards: [],
    submittedAt: project.submittedAt,
  };

  const name = previewProject.name?.trim() || previewProject.teamName || "Project";
  const cover = safeExternalUrl(previewProject.coverImageUrl);
  const tech = TECH_BUCKETS.filter(
    ({ key }) => previewProject.techStack[key].length > 0,
  );
  const embeddedVideo = extractYouTubeVideoId(previewProject.demoVideoUrl);

  return (
    <main className={`public-width ${styles.page}`}>
      <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
        <Link href="/participant/project" className={styles.back}>
          <ChevronLeft aria-hidden className="size-4" />
          Back to project editor
        </Link>
        <div className="inline-flex items-center gap-2 rounded-full bg-primary/15 px-3 py-1 text-xs font-medium text-primary">
          <Eye className="size-3.5" strokeWidth={1.5} aria-hidden />
          <span>
            Showcase preview · Published version{" "}
            {project.submittedRevision ?? project.revision}
          </span>
        </div>
      </div>

      {project.hasUnpublishedChanges && (
        <div className="mb-8 rounded-xl bg-warning/10 px-4 py-3 text-sm text-warning">
          This preview shows your last submitted version — the same copy judges
          and sponsors see. You have newer unpublished edits in your editor.
        </div>
      )}

      <ShowcaseIntro project={previewProject} name={name} cover={cover} />

      <div className={styles.body}>
        <div className={styles.story}>
          <ProjectResources project={previewProject} />
          {previewProject.description?.trim() && (
            <section>
              <h2>About the project</h2>
              <MarkdownProse
                className={styles.prose}
                content={previewProject.description}
              />
            </section>
          )}
          {embeddedVideo && (
            <section>
              <h2>Demo video</h2>
              <YouTubeEmbed
                url={previewProject.demoVideoUrl}
                title={`${name} demo video`}
                className={styles.video}
              />
            </section>
          )}
          <ShowcaseGallery
            name={name}
            images={previewProject.galleryImages}
            cover={cover}
          />
          {previewProject.howItsMade?.trim() && (
            <section>
              <h2>How it was built</h2>
              <MarkdownProse
                className={styles.prose}
                content={previewProject.howItsMade}
              />
            </section>
          )}
          {(previewProject.chains.length > 0 ||
            previewProject.deployments.length > 0) && (
            <section>
              <h2>Chains &amp; deployments</h2>
              {previewProject.chains.length > 0 && (
                <p className="mb-4 font-normal text-muted-foreground">
                  {previewProject.chains.join(", ")}
                </p>
              )}
              <ul className="divide-y divide-foreground/10">
                {previewProject.deployments.map((dep, i) => {
                  const explorer = safeExternalUrl(dep.explorerUrl);
                  return (
                    <li key={i} className="space-y-2 py-4 first:pt-0">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <h3>{dep.contractName}</h3>
                        <span className="text-sm font-normal text-muted-foreground">
                          {dep.chain} · {dep.network}
                        </span>
                      </div>
                      <div className="flex flex-wrap items-center justify-between gap-x-5 gap-y-2">
                        <code className="font-mono text-sm break-all text-foreground/80 tabular-nums">
                          {dep.contractAddress}
                        </code>
                        {explorer && (
                          <a
                            className="inline-flex items-center gap-2 text-sm text-primary hover:underline"
                            href={explorer}
                            target="_blank"
                            rel="noopener noreferrer"
                          >
                            Explorer
                            <ExternalLink className="size-3.5" aria-hidden />
                          </a>
                        )}
                      </div>
                    </li>
                  );
                })}
              </ul>
            </section>
          )}
        </div>
        <aside className={styles.details} aria-label="Project details">
          <ProjectAwards awards={previewProject.awards} />
          <ShowcasePeople members={previewProject.members} />
          {tech.length > 0 && (
            <section>
              <h2>Tech stack</h2>
              <dl className="space-y-4">
                {tech.map(({ key, label }) => (
                  <div key={key}>
                    <dt className="mb-1 text-sm font-normal text-muted-foreground">
                      {label}
                    </dt>
                    <dd className="text-[.96rem] leading-relaxed">
                      {previewProject.techStack[key].join(", ")}
                    </dd>
                  </div>
                ))}
              </dl>
            </section>
          )}
        </aside>
      </div>
    </main>
  );
}

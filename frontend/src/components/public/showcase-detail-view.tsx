"use client";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ChevronLeft, ExternalLink, Lock } from "lucide-react";
import { ProjectResources } from "@/components/projects/project-resources";
import { MarkdownProse } from "@/components/ui/markdown-prose";
import { Skeleton } from "@/components/ui/skeleton";
import {
  YouTubeEmbed,
  extractYouTubeVideoId,
} from "@/components/projects/youtube-embed";
import { ProjectAwards } from "@/components/projects/project-awards";
import { useShowcaseProject } from "@/hooks/queries/use-showcase";
import { safeExternalUrl } from "@/lib/url";
import type { TechStackDto } from "@/types/api/projects";
import { DirectoryError } from "./directory-controls";
import { ShowcaseGallery } from "./showcase-gallery";
import { ShowcaseIntro } from "./showcase-intro";
import { ShowcasePeople } from "./showcase-people";
import styles from "./showcase-detail.module.css";

const TECH_BUCKETS: { key: keyof TechStackDto; label: string }[] = [
  { key: "languages", label: "Languages" },
  { key: "frameworks", label: "Frameworks" },
  { key: "web3Tech", label: "Web3" },
  { key: "aiAndMl", label: "AI & ML" },
  { key: "databasesAndInfra", label: "Databases & infrastructure" },
  { key: "otherTools", label: "Other tools" },
];

export function ShowcaseDetailView({ slug }: { slug: string }) {
  const query = useShowcaseProject(slug);
  if (
    !query.isFetching &&
    (query.error?.status === 404 || query.error?.status === 400)
  )
    notFound();
  const project = query.data;
  const name = project?.name?.trim() || project?.teamName || "Project";
  const cover = safeExternalUrl(project?.coverImageUrl);
  const tech = project
    ? TECH_BUCKETS.filter(({ key }) => project.techStack[key].length)
    : [];
  const embeddedVideo = extractYouTubeVideoId(project?.demoVideoUrl);
  return (
    <main className={`public-width ${styles.page}`} key={slug}>
      <Link href="/showcase" className={styles.back}>
        <ChevronLeft aria-hidden className="size-4" />
        Back to showcase
      </Link>
      {query.isPending ? (
        <div aria-busy="true" aria-label="Loading project">
          <div className={styles.intro}>
            <div className="space-y-5">
              <Skeleton className="h-5 w-36" />
              <Skeleton className="h-16 w-4/5" />
              <Skeleton className="h-14 w-full" />
              <Skeleton className="h-10 w-2/3" />
            </div>
            <Skeleton className="aspect-video w-full rounded-2xl" />
          </div>
          <div className={styles.body}>
            <Skeleton className="h-56 w-full" />
            <Skeleton className="h-40 w-full" />
          </div>
        </div>
      ) : query.error?.status === 403 ? (
        <div className="space-y-3 py-12">
          <Lock className="size-6 text-primary" aria-hidden />
          <h1 className="text-3xl">Showcase locked</h1>
          <p className="text-muted-foreground">
            The public showcase hasn’t opened yet.
          </p>
        </div>
      ) : query.error ? (
        <DirectoryError
          busy={query.isFetching}
          retry={() => void query.refetch()}
        />
      ) : (
        project && (
          <>
            <ShowcaseIntro project={project} name={name} cover={cover} />
            <div className={styles.body}>
              <div className={styles.story}>
                <ProjectResources project={project} />
                {project.description?.trim() && (
                  <section>
                    <h2>About the project</h2>
                    <MarkdownProse
                      className={styles.prose}
                      content={project.description}
                    />
                  </section>
                )}
                {embeddedVideo && (
                  <section>
                    <h2>Demo video</h2>
                    <YouTubeEmbed
                      url={project.demoVideoUrl}
                      title={`${name} demo video`}
                      className={styles.video}
                    />
                  </section>
                )}
                <ShowcaseGallery
                  name={name}
                  images={project.galleryImages}
                  cover={cover}
                />
                {project.howItsMade?.trim() && (
                  <section>
                    <h2>How it was built</h2>
                    <MarkdownProse
                      className={styles.prose}
                      content={project.howItsMade}
                    />
                  </section>
                )}
                {(project.chains.length > 0 ||
                  project.deployments.length > 0) && (
                  <section>
                    <h2>Chains &amp; deployments</h2>
                    {project.chains.length > 0 && (
                      <p className="mb-4 font-normal text-muted-foreground">
                        {project.chains.join(", ")}
                      </p>
                    )}
                    <ul className="divide-y divide-foreground/10">
                      {project.deployments.map((dep, i) => {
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
                                  <ExternalLink
                                    className="size-3.5"
                                    aria-hidden
                                  />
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
                <ProjectAwards awards={project.awards} />
                <ShowcasePeople members={project.members} />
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
                            {project.techStack[key].join(", ")}
                          </dd>
                        </div>
                      ))}
                    </dl>
                  </section>
                )}
              </aside>
            </div>
          </>
        )
      )}
    </main>
  );
}

"use client";

import { useState } from "react";
import {
  Award,
  CodeXml,
  Crown,
  ExternalLink,
  Globe,
  Play,
  Presentation,
} from "lucide-react";

import { buttonVariants } from "@/components/ui/button";
import { MarkdownProse } from "@/components/ui/markdown-prose";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { formatEventDate } from "@/lib/event-format";
import { getInitials, safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";
import type { TechStackDto } from "@/types/api/projects";
import type { SponsorProjectDetailDto } from "@/types/api/sponsor";
import { ReviewGallery } from "./review-gallery";
import { ReviewTracks } from "./review-tracks";

const TECH_BUCKETS: { key: keyof TechStackDto; label: string }[] = [
  { key: "languages", label: "Languages" },
  { key: "frameworks", label: "Frameworks" },
  { key: "web3Tech", label: "Web3" },
  { key: "aiAndMl", label: "AI & ML" },
  { key: "databasesAndInfra", label: "Databases & infra" },
  { key: "otherTools", label: "Other tools" },
];

export function ProjectReview({
  project,
}: {
  project: SponsorProjectDetailDto;
}) {
  const [failedImages, setFailedImages] = useState<Set<string>>(
    () => new Set(),
  );

  const markImageFailed = (url: string) => {
    setFailedImages((prev) => {
      if (prev.has(url)) return prev;
      const next = new Set(prev);
      next.add(url);
      return next;
    });
  };

  const name = project.name?.trim() || "Untitled project";
  const logo = safeExternalUrl(project.logoUrl);
  const tech = TECH_BUCKETS.filter(({ key }) => project.techStack[key].length);
  const hasTracks = project.mySponsorApplications.length > 0;
  const hasBuild = Boolean(
    project.howItsMade?.trim() ||
      tech.length > 0 ||
      project.deployments.length > 0,
  );
  const links = [
    { label: "Watch demo", icon: Play, url: project.demoVideoUrl },
    { label: "Live demo", icon: Globe, url: project.liveDemoUrl },
    { label: "Source code", icon: CodeXml, url: project.sourceCodeUrl },
    { label: "Pitch deck", icon: Presentation, url: project.pitchDeckUrl },
  ].flatMap((item) => {
    const href = safeExternalUrl(item.url);
    return href ? [{ ...item, href }] : [];
  });

  const aboutSection = (
    <section className="space-y-3">
      <h2 className="text-lg font-medium text-foreground">About</h2>
      <MarkdownProse
        content={
          project.description?.trim() ||
          project.tagline ||
          "No description provided"
        }
      />
    </section>
  );

  const tracksSection = hasTracks ? (
    <section className="space-y-5">
      <div className="space-y-1">
        <h2 className="text-lg font-medium text-foreground">Track feedback</h2>
        <p className="text-sm text-muted-foreground">
          Integration notes and feedback submitted by the team for your tracks
        </p>
      </div>
      <ReviewTracks applications={project.mySponsorApplications} />
    </section>
  ) : null;

  const buildSection = hasBuild ? (
    <div className="space-y-12">
      {project.howItsMade?.trim() && (
        <section className="space-y-3">
          <h2 className="text-lg font-medium text-foreground">
            How it was built
          </h2>
          <MarkdownProse content={project.howItsMade} />
        </section>
      )}

      {tech.length > 0 && (
        <section className="space-y-4">
          <h2 className="text-lg font-medium text-foreground">Tech stack</h2>
          <dl className="grid gap-x-8 gap-y-5 sm:grid-cols-2">
            {tech.map(({ key, label }) => (
              <div key={key} className="space-y-1">
                <dt className="text-xs text-muted-foreground">{label}</dt>
                <dd className="text-sm font-normal text-foreground">
                  {project.techStack[key].join(", ")}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      )}

      {project.deployments.length > 0 && (
        <section className="space-y-4">
          <h2 className="text-lg font-medium text-foreground">
            Deployed contracts
          </h2>
          <div className="space-y-3">
            {project.deployments.map((dep, index) => {
              const href = safeExternalUrl(dep.explorerUrl);
              return (
                <div
                  key={index}
                  className="glass-surface space-y-2 rounded-2xl p-5"
                >
                  <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                    <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                      <span className="font-medium text-foreground">
                        {dep.contractName}
                      </span>
                      <span className="font-normal text-muted-foreground">
                        {dep.chain} ·{" "}
                        {dep.network === "MAINNET"
                          ? "Mainnet"
                          : dep.network === "TESTNET"
                            ? "Testnet"
                            : "Local"}
                      </span>
                    </div>
                    {href && (
                      <a
                        href={href}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="inline-flex items-center gap-1 font-normal text-primary hover:underline"
                      >
                        <span>Explorer</span>
                        <ExternalLink
                          className="size-3.5"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                      </a>
                    )}
                  </div>
                  <code className="block select-all break-all font-mono text-xs text-muted-foreground">
                    {dep.contractAddress}
                  </code>
                </div>
              );
            })}
          </div>
        </section>
      )}
    </div>
  ) : null;

  const teamMembersList = (
    <ul className="space-y-3">
      {project.members.map((member) => {
        const avatar = safeExternalUrl(member.avatarUrl);
        return (
          <li
            key={member.userId}
            className="flex items-center justify-between gap-3"
          >
            <div className="flex min-w-0 items-center gap-2.5">
              {avatar && !failedImages.has(avatar) ? (
                /* eslint-disable-next-line @next/next/no-img-element */
                <img
                  className="size-8 shrink-0 rounded-full object-cover"
                  src={avatar}
                  referrerPolicy="no-referrer"
                  alt=""
                  onError={() => markImageFailed(avatar)}
                />
              ) : (
                <span className="grid size-8 shrink-0 place-items-center rounded-full bg-foreground/10 text-xs font-medium text-foreground">
                  {getInitials(member.displayName)}
                </span>
              )}
              <div className="flex min-w-0 items-center gap-1.5">
                <p className="truncate text-sm font-normal text-foreground">
                  {member.displayName}
                </p>
                {member.isLeader && (
                  <Crown
                    className="size-3.5 shrink-0 text-primary"
                    strokeWidth={1.5}
                    aria-label="Team leader"
                  />
                )}
              </div>
            </div>
            <div className="flex shrink-0 items-center gap-2.5 text-xs font-normal">
              {[
                ["GitHub", member.githubUrl],
                ["LinkedIn", member.linkedinUrl],
              ].map(([label, url]) => {
                const href = safeExternalUrl(url);
                return (
                  href && (
                    <a
                      key={label}
                      className="text-muted-foreground transition-colors hover:text-foreground"
                      href={href}
                      target="_blank"
                      rel="noopener noreferrer"
                    >
                      {label}
                    </a>
                  )
                );
              })}
            </div>
          </li>
        );
      })}
    </ul>
  );

  const triggerClass =
    "h-9 flex-none rounded-full px-4 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground data-active:bg-foreground/12 data-active:text-foreground data-active:shadow-none dark:data-active:border-transparent dark:data-active:bg-foreground/12";

  return (
    <div className="space-y-10 pt-4">
      <header className="space-y-6">
        <div className="flex min-w-0 items-start gap-4">
          {logo && !failedImages.has(logo) && (
            /* eslint-disable-next-line @next/next/no-img-element */
            <img
              src={logo}
              referrerPolicy="no-referrer"
              alt=""
              className="size-14 shrink-0 rounded-2xl object-cover"
              onError={() => markImageFailed(logo)}
            />
          )}
          <div className="min-w-0 space-y-1.5">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
              <span className="font-medium text-foreground">
                {project.teamName}
              </span>
              {project.appliedToUs && (
                <span className="text-xs font-medium text-primary">
                  Applied to your track
                </span>
              )}
            </div>
            <h1 className="text-3xl font-medium tracking-[-0.025em] text-foreground sm:text-5xl">
              {name}
            </h1>
            {project.tagline && (
              <p className="max-w-2xl text-base font-normal text-muted-foreground">
                {project.tagline}
              </p>
            )}
          </div>
        </div>

        {links.length > 0 && (
          <div className="flex flex-wrap gap-2.5">
            {links.map(({ label, href, icon: Icon }, i) => (
              <a
                key={label}
                href={href}
                target="_blank"
                rel="noopener noreferrer"
                className={cn(
                  buttonVariants({
                    variant: i === 0 ? "default" : "outline",
                  }),
                  "rounded-full",
                )}
              >
                <Icon
                  className="size-4"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
                <span>{label}</span>
              </a>
            ))}
          </div>
        )}

        <ReviewGallery
          cover={project.coverImageUrl}
          images={project.galleryImages}
          name={name}
        />
      </header>

      <Tabs defaultValue="all" className="flex-col gap-8">
        <div className="w-full overflow-x-auto">
          <TabsList
            aria-label="Project sections"
            className="glass-surface h-auto w-fit rounded-full p-1"
          >
            <TabsTrigger value="all" className={triggerClass}>
              All
            </TabsTrigger>
            <TabsTrigger value="about" className={triggerClass}>
              About
            </TabsTrigger>
            {hasTracks && (
              <TabsTrigger value="tracks" className={triggerClass}>
                Tracks
                <span className="ml-1 font-mono text-xs text-muted-foreground tabular-nums">
                  {project.mySponsorApplications.length}
                </span>
              </TabsTrigger>
            )}
            {hasBuild && (
              <TabsTrigger value="build" className={triggerClass}>
                Build
              </TabsTrigger>
            )}
            <TabsTrigger value="team" className={triggerClass}>
              Team
              <span className="ml-1 font-mono text-xs text-muted-foreground tabular-nums">
                {project.members.length}
              </span>
            </TabsTrigger>
          </TabsList>
        </div>

        <div className="grid gap-10 lg:grid-cols-[minmax(0,1fr)_18rem] lg:items-start lg:gap-12">
          <div className="min-w-0">
            <TabsContent value="all" className="space-y-12">
              {aboutSection}
              {tracksSection}
              {buildSection}
            </TabsContent>

            <TabsContent value="about" className="space-y-8">
              {aboutSection}
            </TabsContent>

            {hasTracks && (
              <TabsContent value="tracks" className="space-y-8">
                {tracksSection}
              </TabsContent>
            )}

            {hasBuild && (
              <TabsContent value="build" className="space-y-8">
                {buildSection}
              </TabsContent>
            )}

            <TabsContent value="team" className="space-y-4">
              <h2 className="text-lg font-medium text-foreground">
                {project.teamName}
              </h2>
              {teamMembersList}
            </TabsContent>
          </div>

          <aside className="space-y-9 lg:sticky lg:top-8">
            <section className="space-y-3">
              <h2 className="text-sm font-medium text-foreground">
                Submission details
              </h2>
              <dl className="space-y-3 text-sm font-normal">
                {project.mainTrack && (
                  <div>
                    <dt className="text-xs text-muted-foreground">
                      Main track
                    </dt>
                    <dd className="mt-0.5 text-foreground">
                      {project.mainTrack.name}
                    </dd>
                  </div>
                )}
                {project.submittedAt && (
                  <div>
                    <dt className="text-xs text-muted-foreground">Submitted</dt>
                    <dd className="mt-0.5 text-foreground tabular-nums">
                      {formatEventDate(project.submittedAt)}
                    </dd>
                  </div>
                )}
                {project.chains.length > 0 && (
                  <div>
                    <dt className="text-xs text-muted-foreground">Chains</dt>
                    <dd className="mt-0.5 text-foreground">
                      {project.chains.join(", ")}
                    </dd>
                  </div>
                )}
                {!project.appliedToUs && !hasTracks && (
                  <div>
                    <dt className="text-xs text-muted-foreground">
                      Your tracks
                    </dt>
                    <dd className="mt-0.5 text-muted-foreground">
                      No application from this team
                    </dd>
                  </div>
                )}
              </dl>
            </section>

            {project.awards.length > 0 && (
              <section className="space-y-3">
                <h2 className="text-sm font-medium text-foreground">Awards</h2>
                <ul className="space-y-3">
                  {project.awards.map((award) => (
                    <li key={award.awardId} className="flex items-start gap-2.5">
                      <Award
                        className="mt-0.5 size-4 shrink-0 text-muted-foreground"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                      <div className="min-w-0 space-y-0.5">
                        <p className="text-sm font-normal text-foreground">
                          {award.prizeName}
                        </p>
                        <p className="text-xs font-normal text-muted-foreground">
                          {award.trackName}
                        </p>
                        <p className="font-mono text-xs font-medium text-primary tabular-nums">
                          {award.prize}
                        </p>
                      </div>
                    </li>
                  ))}
                </ul>
              </section>
            )}

            <section className="space-y-3">
              <div className="flex items-center justify-between gap-2">
                <h2 className="text-sm font-medium text-foreground">Team</h2>
                <span className="font-mono text-xs text-muted-foreground tabular-nums">
                  {project.members.length}
                </span>
              </div>
              {teamMembersList}
            </section>
          </aside>
        </div>
      </Tabs>
    </div>
  );
}

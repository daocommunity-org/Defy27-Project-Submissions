"use client";
import { useState } from "react";
import { ExternalLink } from "lucide-react";
import { ProjectAwards } from "@/components/projects/project-awards";
import { ProjectResources } from "@/components/projects/project-resources";
import {
  extractYouTubeVideoId,
  YouTubeEmbed,
} from "@/components/projects/youtube-embed";
import { ShowcaseGallery } from "@/components/public/showcase-gallery";
import { ShowcaseIntro } from "@/components/public/showcase-intro";
import { ShowcasePeople } from "@/components/public/showcase-people";
import styles from "@/components/public/showcase-detail.module.css";
import { MarkdownProse } from "@/components/ui/markdown-prose";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { safeExternalUrl } from "@/lib/url";
import type { TechStackDto } from "@/types/api/projects";
import type { SponsorProjectDetailDto } from "@/types/api/sponsor";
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
  const [tab, setTab] = useState("all");
  const name = project.name?.trim() || project.teamName;
  const cover = safeExternalUrl(project.coverImageUrl);
  const tech = TECH_BUCKETS.filter(({ key }) => project.techStack[key].length);
  const hasTracks = project.mySponsorApplications.length > 0;
  const hasBuild = Boolean(
    project.howItsMade?.trim() ||
    project.deployments.length ||
    project.chains.length ||
    tech.length,
  );
  const aboutSection = (
    <>
      <section>
        <h2>About the project</h2>
        <MarkdownProse
          className={styles.prose}
          content={
            project.description?.trim() ||
            project.tagline ||
            "No description provided"
          }
        />
      </section>
      {extractYouTubeVideoId(project.demoVideoUrl) && (
        <section>
          <h2>Demo video</h2>
          <YouTubeEmbed
            url={project.demoVideoUrl}
            title={name + " demo video"}
            className={styles.video}
          />
        </section>
      )}
      <ShowcaseGallery
        images={project.galleryImages}
        cover={cover}
        name={name}
      />
    </>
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

  const stackSection = tech.length > 0 && (
    <section className="space-y-4">
      <h2 className="text-lg font-medium text-foreground">Tech stack</h2>
      <dl className="space-y-4">
        {tech.map(({ key, label }) => (
          <div key={key} className="space-y-1">
            <dt className="text-sm font-normal text-muted-foreground">
              {label}
            </dt>
            <dd className="text-sm font-normal text-foreground">
              {project.techStack[key].join(", ")}
            </dd>
          </div>
        ))}
      </dl>
    </section>
  );
  const buildSection = hasBuild ? (
    <>
      {project.howItsMade?.trim() && (
        <section className="space-y-3">
          <h2 className="text-lg font-medium text-foreground">
            How it was built
          </h2>
          <MarkdownProse content={project.howItsMade} />
        </section>
      )}

      {project.chains.length > 0 && (
        <section>
          <h2>Chains</h2>
          <p>{project.chains.join(", ")}</p>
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
                  className="space-y-2 border-b border-border py-4"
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
    </>
  ) : null;

  return (
    <div className={styles.page}>
      <ShowcaseIntro project={project} name={name} cover={cover} />
      <div className={styles.body}>
        <div className={styles.story}>
          <ProjectResources project={project} />
          <Tabs
            value={tab}
            onValueChange={(value) => setTab(String(value))}
            className="min-w-0 gap-7"
          >
            <div className="overflow-x-auto pb-1">
              <TabsList
                variant="line"
                aria-label="Project sections"
                className="gap-5 px-0"
              >
                <TabsTrigger value="all">All</TabsTrigger>
                <TabsTrigger value="about">About</TabsTrigger>
                {hasTracks && (
                  <TabsTrigger value="tracks">
                    Tracks ({project.mySponsorApplications.length})
                  </TabsTrigger>
                )}
                {hasBuild && <TabsTrigger value="build">Build</TabsTrigger>}
                {project.members.length > 0 && (
                  <TabsTrigger value="team">
                    Team ({project.members.length})
                  </TabsTrigger>
                )}
              </TabsList>
            </div>
            <TabsContent value="all" className={styles.story}>
              {aboutSection}
              {tracksSection}
              {buildSection}
            </TabsContent>
            <TabsContent value="about" className={styles.story}>
              {aboutSection}
            </TabsContent>
            {hasTracks && (
              <TabsContent value="tracks">{tracksSection}</TabsContent>
            )}
            {hasBuild && (
              <TabsContent value="build" className={styles.story}>
                {buildSection}
                {stackSection}
              </TabsContent>
            )}
            {project.members.length > 0 && (
              <TabsContent value="team">
                <ShowcasePeople members={project.members} />
              </TabsContent>
            )}
          </Tabs>
        </div>
        <aside className={styles.details} aria-label="Project details">
          <ProjectAwards awards={project.awards} />
          <section>
            <h2>Your tracks</h2>
            <p className="text-sm font-normal text-muted-foreground">
              {project.appliedToUs || hasTracks
                ? "Applied to your track"
                : "No application from this team"}
            </p>
          </section>
          {tab !== "team" && <ShowcasePeople members={project.members} />}
          {tab !== "build" && stackSection}
        </aside>
      </div>
    </div>
  );
}

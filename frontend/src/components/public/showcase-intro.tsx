import Link from "next/link";
import { useState } from "react";
import { Globe } from "lucide-react";
import { safeExternalUrl } from "@/lib/url";
import type { ShowcaseProjectDetailDto } from "@/types/api/public";
import styles from "./showcase-detail.module.css";

export function ShowcaseIntro({
  project,
  name,
  cover,
}: {
  project: ShowcaseProjectDetailDto;
  name: string;
  cover: string | null;
}) {
  const [failed, setFailed] = useState<string[]>([]);
  const logo = safeExternalUrl(project.logoUrl);
  const demo = safeExternalUrl(project.liveDemoUrl);
  return (
    <header className={styles.intro}>
      <div className={styles.identity}>
        <div className="flex flex-wrap items-center gap-4 empty:hidden">
          {logo && logo !== cover && !failed.includes(logo) && (
            // eslint-disable-next-line @next/next/no-img-element
            <img
              src={logo}
              alt=""
              className="size-12 rounded-xl object-contain"
              referrerPolicy="no-referrer"
              onError={() => setFailed((prev) => [...prev, logo])}
            />
          )}
          {project.mainTrack && (
            <Link
              className="text-sm text-primary hover:underline underline-offset-4"
              href={`/tracks/${encodeURIComponent(project.mainTrack.id)}`}
            >
              {project.mainTrack.name}
            </Link>
          )}
        </div>
        <h1>{name}</h1>
        {project.tagline?.trim() && (
          <p className={styles.tagline}>{project.tagline}</p>
        )}
        <p className={styles.byline}>
          By{" "}
          <strong className="font-medium text-foreground">
            {project.teamName}
          </strong>
        </p>
        {demo && (
          <a
            className="public-action action-lime mt-1 gap-2"
            href={demo}
            target="_blank"
            rel="noopener noreferrer"
          >
            <Globe className="size-4" strokeWidth={1.75} aria-hidden />
            Live demo
          </a>
        )}
      </div>
      {cover && !failed.includes(cover) && (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          className={styles.cover}
          src={cover}
          alt={`${name} cover`}
          referrerPolicy="no-referrer"
          fetchPriority="high"
          onError={() => setFailed((prev) => [...prev, cover])}
        />
      )}
    </header>
  );
}

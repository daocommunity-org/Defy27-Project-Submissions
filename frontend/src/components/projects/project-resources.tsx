import { Code2, Presentation, CirclePlay } from "lucide-react";
import { extractYouTubeVideoId } from "./youtube-embed";
import { safeExternalUrl } from "@/lib/url";
import type { ShowcaseProjectDetailDto } from "@/types/api/public";
import styles from "@/components/public/showcase-detail.module.css";
export function ProjectResources({
  project,
}: {
  project: Pick<
    ShowcaseProjectDetailDto,
    "sourceCodeUrl" | "pitchDeckUrl" | "demoVideoUrl"
  >;
}) {
  const embeddedVideo = extractYouTubeVideoId(project.demoVideoUrl);
  const resources = [
    { label: "Source code", url: project.sourceCodeUrl, Icon: Code2 },
    { label: "Pitch deck", url: project.pitchDeckUrl, Icon: Presentation },
    {
      label: "Demo video",
      url: embeddedVideo ? null : project.demoVideoUrl,
      Icon: CirclePlay,
    },
  ].flatMap(({ label, url, Icon }) => {
    const href = safeExternalUrl(url);
    return href ? [{ label, href, Icon }] : [];
  });
  if (!resources.length) return null;
  return (
    <nav className={styles.resources} aria-label="Project links">
      {resources.map(({ label, href, Icon }) => (
        <a key={label} href={href} target="_blank" rel="noopener noreferrer">
          <Icon aria-hidden className="size-4" strokeWidth={1.75} />
          {label}
        </a>
      ))}
    </nav>
  );
}

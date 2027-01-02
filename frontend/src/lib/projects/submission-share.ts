import type { ProjectDetailDto } from "@/types/api/projects";

type ShareProject = Pick<
  ProjectDetailDto,
  "name" | "tagline" | "liveDemoUrl" | "sourceCodeUrl"
>;

export function submissionShare(
  project: ShareProject,
  team: string,
  track?: string,
) {
  const name = project.name?.trim() || "our project";
  const tagline = project.tagline?.trim();
  const demo = project.liveDemoUrl;
  const source = project.sourceCodeUrl;
  const link = demo || source;
  const organizer = "https://www.linkedin.com/company/daovitcc/posts/";

  // Reserve 23 characters for X's shortened link and allow two per code point.
  const intro = "We submitted to Defy '27! @defy_2027\n\n";
  const budget = Math.floor((280 - intro.length - (link ? 25 : 0)) / 2);
  const summary = Array.from([name, tagline].filter(Boolean).join(" — "));
  const excerpt =
    summary.length > budget
      ? summary
          .slice(0, budget - 1)
          .join("")
          .trimEnd() + "…"
      : summary.join("");
  const tweet = intro + excerpt + (link ? "\n\n" + link : "");
  const details = [
    `Our team, ${team}, just submitted ${name} to Defy '27!`,
    tagline,
    track && `Track: ${track}`,
  ]
    .filter(Boolean)
    .join("\n\n");
  const credit = `Thanks to DAO Community for organizing Defy '27!\n${organizer}`;
  let body = details;
  for (const line of [
    demo && `Try it: ${demo}`,
    source && `Source code: ${source}`,
  ]) {
    if (line && body.length + line.length + credit.length + 4 <= 3000) {
      body += "\n\n" + line;
    }
  }
  const post = body + "\n\n" + credit;

  return {
    x:
      "https://twitter.com/intent/tweet?" +
      new URLSearchParams({ text: tweet }),
    linkedin:
      "https://www.linkedin.com/feed/?" +
      new URLSearchParams({ shareActive: "true", text: post }),
    post,
  };
}

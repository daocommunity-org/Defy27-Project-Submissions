import type { ProjectDetailDto } from "@/types/api/projects";

type ShareProject = Pick<
  ProjectDetailDto,
  "name" | "tagline" | "liveDemoUrl" | "sourceCodeUrl"
>;

export function submissionShare(
  project: ShareProject,
  team: string,
  track?: string,
  plainDescription = "",
) {
  const name = project.name?.trim() || "our project";
  const tagline = project.tagline?.trim();
  const demo = project.liveDemoUrl;
  const source = project.sourceCodeUrl;
  const link = demo || source;
  const organizer = "https://www.linkedin.com/company/daovitcc/posts/";

  const canSegment = typeof Intl.Segmenter === "function";
  const firstSentence =
    canSegment &&
    new Intl.Segmenter("en", { granularity: "sentence" })
      .segment(plainDescription.trim())
      .containing(0)
      ?.segment.trim();
  const description =
    firstSentence && firstSentence.length <= 180
      ? firstSentence
      : tagline || "";
  const subtitle = tagline && tagline !== description ? tagline : "";
  const intro = `We built ${name} for Defy ’27 @defy_2027`;
  // Count non-ASCII conservatively and reserve X's shortened link plus spacing.
  const budget = 280 - (link ? 25 : 0);
  const weight = (text: string) =>
    Array.from(text).reduce(
      (sum, char) => sum + (char.charCodeAt(0) > 127 ? 2 : 1),
      0,
    );
  const lines = [intro, subtitle, description].filter(Boolean);
  if (weight(lines.join("\n\n")) > budget && subtitle) lines.splice(1, 1);
  let tweet = lines.join("\n\n");
  if (weight(tweet) > budget) {
    const room = budget - weight(intro) - 4;
    let excerpt = "";
    const segments = canSegment
      ? Array.from(
          new Intl.Segmenter("en").segment(description),
          ({ segment }) => segment,
        )
      : Array.from(description);
    for (const segment of segments) {
      if (weight(excerpt + segment) > room) break;
      excerpt += segment;
    }
    tweet = intro + "\n\n" + excerpt.replace(/\s+\S*$/, "").trimEnd() + "…";
  }
  if (link) tweet += "\n\n" + link;

  const event = track ? `the ${track} track at Defy ’27` : "Defy ’27";
  const details = [
    `My team, ${team}, built ${name} for ${event}.`,
    subtitle,
    description,
  ]
    .filter(Boolean)
    .join("\n\n");
  const credit = `Thanks to DAO Community for hosting Defy ’27.\n${organizer}`;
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
    description,
    x:
      "https://twitter.com/intent/tweet?" +
      new URLSearchParams({ text: tweet }),
    linkedin:
      "https://www.linkedin.com/feed/?" +
      new URLSearchParams({ shareActive: "true", text: post }),
    post,
  };
}

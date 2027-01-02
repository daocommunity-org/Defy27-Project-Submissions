export type ProjectStepId =
  | "basics"
  | "track"
  | "media"
  | "tech"
  | "sponsors"
  | "review";

export interface MissingFieldInfo {
  label: string;
  step: ProjectStepId;
}

const EXACT_LABELS: Record<string, MissingFieldInfo> = {
  name: { label: "Project name (3–80 characters)", step: "basics" },
  tagline: { label: "Short tagline", step: "basics" },
  description: { label: "Project description", step: "basics" },
  howItsMade: { label: "How it was built", step: "basics" },
  mainTrackId: { label: "Main track selection", step: "track" },
  sourceCodeUrl: { label: "Source code link", step: "track" },
  liveDemoUrl: { label: "Live demo link", step: "track" },
  logoUrl: { label: "Project logo", step: "media" },
  coverImageUrl: { label: "Cover image", step: "media" },
  galleryImages: { label: "At least 3 gallery screenshots", step: "media" },
  demoVideoUrl: { label: "YouTube demo video link", step: "media" },
  "techStack.languages": {
    label: "At least one programming language",
    step: "tech",
  },
  chains: { label: "At least one target chain", step: "tech" },
};

const SPONSOR_FIELD_LABELS: Record<string, string> = {
  integrationExplanation: "integration explanation",
  codeReferenceUrls: "code reference link",
  feedbackRating: "feedback rating (1–10)",
  feedbackComment: "feedback comment",
};

export function describeMissingField(field: string): MissingFieldInfo {
  if (Object.hasOwn(EXACT_LABELS, field)) {
    return EXACT_LABELS[field];
  }

  const sponsorMatch = /^sponsorApplications\[(\d+)\]\.(.+)$/.exec(field);
  if (sponsorMatch) {
    const idx = Number.parseInt(sponsorMatch[1], 10) + 1;
    const key = sponsorMatch[2];
    const detail = Object.hasOwn(SPONSOR_FIELD_LABELS, key)
      ? SPONSOR_FIELD_LABELS[key]
      : "required detail";
    return {
      label: `Sponsor track ${idx}: ${detail}`,
      step: "sponsors",
    };
  }

  return { label: "Complete remaining required fields", step: "review" };
}

export const TOTAL_CORE_REQUIRED_ITEMS = 13;

export function countCompletedCoreItems(missingFields: string[]): number {
  const missingCore = missingFields.filter((f) =>
    Object.hasOwn(EXACT_LABELS, f),
  ).length;
  return Math.max(0, TOTAL_CORE_REQUIRED_ITEMS - missingCore);
}

import type { Metadata } from "next";

import { PublicLandingView } from "@/components/public/landing-view";
import { buildPageMetadata, DEFAULT_DESCRIPTION } from "@/lib/seo/config";

export const metadata: Metadata = buildPageMetadata({
  absoluteTitle: "Defy '27 | Hackathon Project Submissions",
  description: DEFAULT_DESCRIPTION,
  path: "/",
});

export default function HomePage() {
  return <PublicLandingView />;
}

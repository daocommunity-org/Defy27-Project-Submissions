import type { Metadata } from "next";

import { PublicTracksView } from "@/components/public/tracks-view";
import { buildPageMetadata } from "@/lib/seo/config";

export const metadata: Metadata = buildPageMetadata({
  title: "Tracks & Prizes",
  description:
    "Browse main hackathon tracks, sponsor bounties, and prize tiers for Defy '27.",
  path: "/tracks",
});

export default function TracksPage() {
  return <PublicTracksView />;
}

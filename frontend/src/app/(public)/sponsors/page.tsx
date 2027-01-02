import type { Metadata } from "next";

import { PublicSponsorsView } from "@/components/public/sponsors-view";
import { buildPageMetadata } from "@/lib/seo/config";

export const metadata: Metadata = buildPageMetadata({
  title: "Sponsors",
  description:
    "Meet the organizations and ecosystems supporting Defy '27 with tracks and prizes.",
  path: "/sponsors",
});

export default function SponsorsPage() {
  return <PublicSponsorsView />;
}

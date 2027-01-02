import type { Metadata } from "next";

import { PublicSponsorDetailView } from "@/components/public/sponsor-detail-view";
import { buildPageMetadata, truncateDescription } from "@/lib/seo/config";
import { fetchPublicSponsor } from "@/lib/seo/server-fetch";

export async function generateMetadata({
  params,
}: {
  params: Promise<{ sponsorId: string }>;
}): Promise<Metadata> {
  const { sponsorId } = await params;
  const sponsor = await fetchPublicSponsor(sponsorId);
  const path = `/sponsors/${encodeURIComponent(sponsorId)}`;

  if (!sponsor) {
    return buildPageMetadata({
      title: "Sponsor",
      description: "View hackathon sponsor details on Defy '27.",
      path,
      noIndex: true,
    });
  }

  const description = truncateDescription(
    sponsor.description,
    `${sponsor.name} sponsor profile on Defy '27.`,
  );

  return buildPageMetadata({
    title: sponsor.name,
    description,
    path,
    image: sponsor.logoUrl,
  });
}

export default async function SponsorDetailPage({
  params,
}: {
  params: Promise<{ sponsorId: string }>;
}) {
  const { sponsorId } = await params;
  return <PublicSponsorDetailView sponsorId={sponsorId} />;
}

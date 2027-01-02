import type { Metadata } from "next";

import { PublicTrackDetailView } from "@/components/public/track-detail-view";
import { buildPageMetadata, truncateDescription } from "@/lib/seo/config";
import { fetchPublicTrack } from "@/lib/seo/server-fetch";

export async function generateMetadata({
  params,
}: {
  params: Promise<{ trackId: string }>;
}): Promise<Metadata> {
  const { trackId } = await params;
  const track = await fetchPublicTrack(trackId);
  const path = `/tracks/${encodeURIComponent(trackId)}`;

  if (!track) {
    return buildPageMetadata({
      title: "Track",
      description: "View hackathon track details and prizes on Defy '27.",
      path,
      noIndex: true,
    });
  }

  const prizeSummary =
    track.prizes.length > 0
      ? ` ${track.prizes.length} ${track.prizes.length === 1 ? "prize" : "prizes"}.`
      : "";
  const description = truncateDescription(
    track.description,
    `${track.name} track on Defy '27.${prizeSummary}`,
  );

  return buildPageMetadata({
    title: track.name,
    description,
    path,
    image: track.sponsor?.logoUrl,
  });
}

export default async function TrackDetailPage({
  params,
}: {
  params: Promise<{ trackId: string }>;
}) {
  const { trackId } = await params;
  return <PublicTrackDetailView trackId={trackId} />;
}

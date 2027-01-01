import { PublicTrackDetailView } from "@/components/public/track-detail-view";

export default async function TrackDetailPage({
  params,
}: {
  params: Promise<{ trackId: string }>;
}) {
  const { trackId } = await params;
  return <PublicTrackDetailView trackId={trackId} />;
}

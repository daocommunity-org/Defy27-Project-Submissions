import { PublicSponsorDetailView } from "@/components/public/sponsor-detail-view";

export default async function SponsorDetailPage({
  params,
}: {
  params: Promise<{ sponsorId: string }>;
}) {
  const { sponsorId } = await params;
  return <PublicSponsorDetailView sponsorId={sponsorId} />;
}

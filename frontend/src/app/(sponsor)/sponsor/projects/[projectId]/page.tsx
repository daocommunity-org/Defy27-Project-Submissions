import { SponsorProjectDetailView } from "@/components/sponsor/project-detail-view";

export default async function SponsorProjectDetailPage({
  params,
}: {
  params: Promise<{ projectId: string }>;
}) {
  const { projectId } = await params;
  return <SponsorProjectDetailView projectId={projectId} />;
}

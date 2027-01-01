import { AdminTeamDetailView } from "@/components/admin/team-detail-view";

export default async function AdminTeamDetailPage({
  params,
}: {
  params: Promise<{ teamId: string }>;
}) {
  const { teamId } = await params;
  return <AdminTeamDetailView teamId={teamId} />;
}

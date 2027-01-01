import { AdminTeamDetailView } from "@/components/admin/team-detail-view";

export default async function OcTeamDetailPage({
  params,
}: {
  params: Promise<{ teamId: string }>;
}) {
  const { teamId } = await params;
  return (
    <AdminTeamDetailView
      teamId={teamId}
      basePath="/oc"
      canManage={false}
      index="04"
    />
  );
}

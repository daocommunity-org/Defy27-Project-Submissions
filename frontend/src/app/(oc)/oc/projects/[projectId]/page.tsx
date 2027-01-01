import { AdminProjectDetailView } from "@/components/admin/project-detail-view";

export default async function OcProjectDetailPage({
  params,
}: {
  params: Promise<{ projectId: string }>;
}) {
  const { projectId } = await params;
  return (
    <AdminProjectDetailView
      projectId={projectId}
      basePath="/oc"
      canManage={false}
      index="05"
    />
  );
}

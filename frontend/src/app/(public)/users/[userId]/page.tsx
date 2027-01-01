import { PublicProfileView } from "@/components/public/public-profile-view";

export default async function PublicProfilePage({
  params,
}: {
  params: Promise<{ userId: string }>;
}) {
  const { userId } = await params;
  return <PublicProfileView userId={userId} />;
}

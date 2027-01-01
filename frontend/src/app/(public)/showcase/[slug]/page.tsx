import { ShowcaseDetailView } from "@/components/public/showcase-detail-view";

export default async function ShowcaseProjectDetailPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  return <ShowcaseDetailView slug={slug} />;
}

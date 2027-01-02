import type { Metadata } from "next";

import { ShowcaseDetailView } from "@/components/public/showcase-detail-view";
import {
  buildPageMetadata,
  SITE_URL,
  truncateDescription,
} from "@/lib/seo/config";
import { fetchShowcaseProject } from "@/lib/seo/server-fetch";
import { safeExternalUrl } from "@/lib/url";

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const project = await fetchShowcaseProject(slug);
  const path = `/showcase/${encodeURIComponent(slug)}`;

  if (!project) {
    return buildPageMetadata({
      title: "Project",
      description: "View this project submission on Defy '27.",
      path,
      noIndex: true,
    });
  }

  const projectName = project.name?.trim() || "Untitled Project";
  const description = truncateDescription(
    project.tagline || project.description,
    `${projectName} submission on Defy '27.`,
  );

  return buildPageMetadata({
    title: projectName,
    description,
    path,
    image: project.coverImageUrl ?? project.logoUrl,
    type: "article",
  });
}

export default async function ShowcaseProjectDetailPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const project = await fetchShowcaseProject(slug);
  const safeSourceUrl = safeExternalUrl(project?.sourceCodeUrl);
  const safeImageUrl = safeExternalUrl(project?.coverImageUrl);
  const jsonLd = project
    ? {
        "@context": "https://schema.org",
        "@type": "SoftwareSourceCode",
        name: project.name?.trim() || "Untitled Project",
        description: truncateDescription(
          project.tagline || project.description,
        ),
        url: `${SITE_URL}/showcase/${encodeURIComponent(project.slug)}`,
        ...(safeSourceUrl ? { codeRepository: safeSourceUrl } : {}),
        ...(safeImageUrl ? { image: safeImageUrl } : {}),
      }
    : null;

  return (
    <>
      {jsonLd && (
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{
            __html: JSON.stringify(jsonLd).replace(/</g, "\\u003c"),
          }}
        />
      )}
      <ShowcaseDetailView slug={slug} />
    </>
  );
}

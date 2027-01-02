import type { MetadataRoute } from "next";

import { SITE_URL } from "@/lib/seo/config";
import {
  fetchPublicEvent,
  fetchPublicSponsorsPage,
  fetchPublicTracksPage,
  fetchShowcaseProjectsPage,
} from "@/lib/seo/server-fetch";

export const revalidate = 60;

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const staticEntries: MetadataRoute.Sitemap = [
    {
      url: `${SITE_URL}/`,
      changeFrequency: "daily",
      priority: 1,
    },
    {
      url: `${SITE_URL}/showcase`,
      changeFrequency: "hourly",
      priority: 0.9,
    },
    {
      url: `${SITE_URL}/tracks`,
      changeFrequency: "daily",
      priority: 0.9,
    },
    {
      url: `${SITE_URL}/sponsors`,
      changeFrequency: "daily",
      priority: 0.8,
    },
  ];

  const [event, tracksPage, sponsorsPage] = await Promise.all([
    fetchPublicEvent(),
    fetchPublicTracksPage(),
    fetchPublicSponsorsPage(),
  ]);

  const trackEntries: MetadataRoute.Sitemap = (tracksPage?.items ?? []).map(
    (track) => ({
      url: `${SITE_URL}/tracks/${encodeURIComponent(track.id)}`,
      changeFrequency: "weekly",
      priority: 0.8,
    }),
  );

  const sponsorEntries: MetadataRoute.Sitemap = (sponsorsPage?.items ?? []).map(
    (sponsor) => ({
      url: `${SITE_URL}/sponsors/${encodeURIComponent(sponsor.id)}`,
      changeFrequency: "weekly",
      priority: 0.7,
    }),
  );

  let showcaseEntries: MetadataRoute.Sitemap = [];
  if (event?.showcaseOpen) {
    const projectsPage = await fetchShowcaseProjectsPage();
    showcaseEntries = (projectsPage?.items ?? []).map((project) => ({
      url: `${SITE_URL}/showcase/${encodeURIComponent(project.slug)}`,
      lastModified: project.submittedAt ?? undefined,
      changeFrequency: "weekly",
      priority: 0.8,
    }));
  }

  return [
    ...staticEntries,
    ...trackEntries,
    ...sponsorEntries,
    ...showcaseEntries,
  ];
}

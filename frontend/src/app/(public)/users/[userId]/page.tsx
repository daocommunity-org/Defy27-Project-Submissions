import type { Metadata } from "next";

import { PublicProfileView } from "@/components/public/public-profile-view";
import { buildPageMetadata } from "@/lib/seo/config";
import { fetchPublicUser } from "@/lib/seo/server-fetch";

export async function generateMetadata({
  params,
}: {
  params: Promise<{ userId: string }>;
}): Promise<Metadata> {
  const { userId } = await params;
  const profile = await fetchPublicUser(userId);
  const path = `/users/${encodeURIComponent(userId)}`;

  if (!profile) {
    return buildPageMetadata({
      title: "Profile",
      description: "View this profile on Defy '27.",
      path,
      type: "profile",
      noIndex: true,
    });
  }

  const roleLabel =
    profile.role === "PARTICIPANT"
      ? "Participant"
      : profile.role === "SPONSOR"
        ? "Sponsor"
        : profile.role === "OC"
          ? "Organizing Committee"
          : "Organizer";

  return buildPageMetadata({
    title: profile.displayName,
    description: `${roleLabel} profile on Defy '27.`,
    path,
    image: profile.avatarUrl,
    type: "profile",
  });
}

export default async function PublicProfilePage({
  params,
}: {
  params: Promise<{ userId: string }>;
}) {
  const { userId } = await params;
  return <PublicProfileView userId={userId} />;
}

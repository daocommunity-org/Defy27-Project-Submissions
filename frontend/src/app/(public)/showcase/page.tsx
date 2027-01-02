import type { Metadata } from "next";
import { Suspense } from "react";
import { DirectorySkeleton } from "@/components/public/directory-skeleton";
import { PublicHeading } from "@/components/public/public-heading";
import { ShowcaseView } from "@/components/public/showcase-view";
import { buildPageMetadata } from "@/lib/seo/config";

export const metadata: Metadata = buildPageMetadata({
  title: "Showcase",
  description:
    "Explore submitted projects, demos, and prize winners from Defy '27.",
  path: "/showcase",
});

export default function ShowcasePage() {
  return (
    <Suspense
      fallback={
        <>
          <PublicHeading
            title="Project showcase"
            description="Submitted projects and prize winners from Defy ’27"
          />
          <main className="public-width pt-9 pb-16">
            <DirectorySkeleton kind="projects" filters />
          </main>
        </>
      }
    >
      <ShowcaseView />
    </Suspense>
  );
}

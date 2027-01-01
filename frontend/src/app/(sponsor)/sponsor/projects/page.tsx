import { Suspense } from "react";

import { SponsorProjectsView } from "@/components/sponsor/projects-view";
import { Skeleton } from "@/components/ui/skeleton";

function ProjectsFallback() {
  return (
    <div
      className="w-full space-y-6 px-6 py-8 sm:px-8"
      aria-busy="true"
      aria-label="Loading projects"
    >
      <Skeleton className="h-12 w-64 rounded-sm bg-card" />
      <Skeleton className="h-10 w-full rounded-sm bg-card" />
      <div className="space-y-3">
        {[0, 1, 2, 3, 4].map((row) => (
          <Skeleton key={row} className="h-14 w-full rounded-sm bg-card" />
        ))}
      </div>
    </div>
  );
}

export default function SponsorProjectsPage() {
  return (
    <Suspense fallback={<ProjectsFallback />}>
      <SponsorProjectsView />
    </Suspense>
  );
}

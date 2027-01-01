import { Suspense } from "react";

import { ProjectView } from "@/components/projects/project-view";
import { Skeleton } from "@/components/ui/skeleton";

export default function ParticipantProjectPage() {
  return (
    <Suspense
      fallback={
        <div
          className="mx-auto w-full max-w-6xl space-y-8 px-6 py-8 sm:px-10"
          aria-busy="true"
        >
          <Skeleton className="h-12 w-64 rounded-sm bg-card" />
          <div className="grid gap-8 lg:grid-cols-[220px_minmax(0,1fr)]">
            <Skeleton className="h-64 w-full rounded-sm bg-card" />
            <Skeleton className="h-96 w-full rounded-sm bg-card" />
          </div>
        </div>
      }
    >
      <ProjectView />
    </Suspense>
  );
}

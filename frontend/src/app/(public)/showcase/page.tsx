import { Suspense } from "react";

import { ShowcaseView } from "@/components/public/showcase-view";
import { Skeleton } from "@/components/ui/skeleton";

function ShowcaseFallback() {
  return (
    <div
      className="w-full space-y-6 px-6 py-8 sm:px-8"
      aria-busy="true"
      aria-label="Loading showcase"
    >
      <Skeleton className="h-12 w-64 rounded-sm bg-card" />
      <Skeleton className="h-10 w-full rounded-sm bg-card" />
      <div className="grid gap-8 sm:grid-cols-2 lg:grid-cols-3">
        {[0, 1, 2].map((i) => (
          <Skeleton key={i} className="h-64 w-full rounded-sm bg-card" />
        ))}
      </div>
    </div>
  );
}

export default function ShowcasePage() {
  return (
    <Suspense fallback={<ShowcaseFallback />}>
      <ShowcaseView />
    </Suspense>
  );
}

import { OverviewLoading } from "./overview-loading";
import { Skeleton } from "@/components/ui/skeleton";

export function WorkspaceLoading() {
  return (
    <div
      aria-busy="true"
      aria-label="Loading workspace"
      className="defy-theme min-h-svh py-7"
    >
      <div className="public-width space-y-10">
        <div className="flex flex-wrap items-center justify-between gap-6">
          <Skeleton className="h-8 w-28 rounded-xl" />
          <Skeleton className="order-last h-12 w-full max-w-sm rounded-full md:order-none" />
          <Skeleton className="h-10 w-24 rounded-full" />
        </div>
        <OverviewLoading />
      </div>
    </div>
  );
}

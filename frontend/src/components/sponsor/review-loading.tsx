import { Skeleton } from "@/components/ui/skeleton";

export function ReviewLoading() {
  return (
    <div
      aria-label="Loading project"
      aria-busy="true"
      className="space-y-12 pt-6"
    >
      <div className="grid items-center gap-8 lg:grid-cols-[.94fr_1.15fr]">
        <div className="space-y-5">
          <Skeleton className="h-5 w-36" />
          <Skeleton className="h-16 w-4/5" />
          <Skeleton className="h-12 w-full" />
          <Skeleton className="h-11 w-36 rounded-full" />
        </div>
        <Skeleton className="aspect-video w-full rounded-2xl" />
      </div>
      <div className="grid gap-12 border-t border-border pt-10 lg:grid-cols-[2fr_1fr]">
        <div className="space-y-5">
          <Skeleton className="h-8 w-3/5" />
          <Skeleton className="h-5 w-full" />
          <Skeleton className="h-5 w-4/5" />
        </div>
        <Skeleton className="h-44 w-full" />
      </div>
    </div>
  );
}

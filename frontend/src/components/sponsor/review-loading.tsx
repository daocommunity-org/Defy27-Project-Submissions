import { Skeleton } from "@/components/ui/skeleton";

export function ReviewLoading() {
  return (
    <div aria-label="Loading project" aria-busy="true" className="space-y-8 pt-4">
      <div className="space-y-4">
        <Skeleton className="h-4 w-36" />
        <Skeleton className="h-11 w-2/5 max-w-md" />
        <Skeleton className="h-5 w-3/5 max-w-xl" />
        <div className="flex flex-wrap gap-2.5 pt-2">
          <Skeleton className="h-10 w-32 rounded-full" />
          <Skeleton className="h-10 w-28 rounded-full" />
          <Skeleton className="h-10 w-32 rounded-full" />
        </div>
        <Skeleton className="aspect-[16/7] w-full rounded-2xl" />
      </div>
      <div className="grid gap-12 border-t border-border pt-10 lg:grid-cols-[minmax(0,1fr)_20rem] lg:gap-16">
        <div className="space-y-4">
          <Skeleton className="h-6 w-32" />
          <Skeleton className="h-4 w-full" />
          <Skeleton className="h-4 w-5/6" />
          <Skeleton className="h-4 w-2/3" />
        </div>
        <div className="space-y-4">
          <Skeleton className="h-5 w-32" />
          <Skeleton className="h-4 w-full" />
          <Skeleton className="h-4 w-3/4" />
        </div>
      </div>
    </div>
  );
}

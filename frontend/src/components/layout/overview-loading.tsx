import { Skeleton } from "@/components/ui/skeleton";

export function OverviewLoading() {
  return (
    <div
      aria-busy="true"
      aria-label="Loading overview"
      className="space-y-12 pt-14"
    >
      <div className="space-y-4">
        <Skeleton className="h-4 w-36" />
        <Skeleton className="h-12 w-3/5 max-w-lg" />
        <Skeleton className="h-5 w-4/5 max-w-sm" />
        <Skeleton className="h-11 w-40 rounded-full" />
      </div>
      <div className="grid gap-12 pt-6 md:grid-cols-[2fr_1fr]">
        {[0, 1].map((col) => (
          <div key={col} className="space-y-6">
            <Skeleton className="h-7 w-44" />
            {[0, 1, 2].map((i) => (
              <div key={i} className="flex items-center gap-4">
                <Skeleton className="size-9 rounded-full" />
                <Skeleton className="h-4 w-2/3" />
              </div>
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}

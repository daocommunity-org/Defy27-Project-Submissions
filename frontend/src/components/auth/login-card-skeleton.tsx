import { Skeleton } from "@/components/ui/skeleton";

export function LoginCardSkeleton() {
  return (
    <div className="w-full space-y-6" aria-busy="true" aria-label="Loading">
      <div className="space-y-2">
        <Skeleton className="mb-3 size-10 rounded-sm bg-card" />
        <Skeleton className="h-8 w-28 rounded-sm bg-card" />
        <Skeleton className="h-4 w-64 rounded-sm bg-card" />
      </div>
      <Skeleton className="h-11 w-full rounded-sm bg-card" />
    </div>
  );
}

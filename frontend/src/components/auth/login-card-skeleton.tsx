import { Skeleton } from "@/components/ui/skeleton";

export function LoginCardSkeleton() {
  return (
    <div className="w-full space-y-6" aria-busy="true" aria-label="Loading">
      <div className="space-y-2 text-center">
        <Skeleton className="mx-auto mb-5 size-10 rounded-sm bg-muted" />
        <Skeleton className="mx-auto h-8 w-24 rounded-sm bg-muted" />
        <Skeleton className="mx-auto h-3.5 w-60 rounded-sm bg-muted" />
      </div>
      <Skeleton className="h-12 w-full rounded-full bg-muted" />
      <div className="border-t border-border/80 pt-5">
        <Skeleton className="mx-auto h-3.5 w-48 rounded-sm bg-muted" />
      </div>
    </div>
  );
}

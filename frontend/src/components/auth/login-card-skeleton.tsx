import { Skeleton } from "@/components/ui/skeleton";

export function LoginCardSkeleton() {
  return (
    <div className="w-full space-y-6">
      <div className="space-y-2">
        <Skeleton className="h-7 w-28 bg-card" />
        <Skeleton className="h-4 w-64 bg-card" />
      </div>
      <Skeleton className="h-11 w-full rounded-lg bg-card" />
    </div>
  );
}

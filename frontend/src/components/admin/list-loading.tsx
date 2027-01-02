import { Skeleton } from "@/components/ui/skeleton";

export function ListLoading({
  label,
  compact = false,
}: {
  label: string;
  compact?: boolean;
}) {
  return (
    <div aria-label={label} aria-busy="true" className="space-y-6 py-3">
      {[0, 1, 2, 3, 4].map((row) => (
        <div key={row} className="flex items-center justify-between gap-6">
          <div className="w-1/2 space-y-2">
            <Skeleton className="h-5 w-48 max-w-full" />
            <Skeleton className="h-4 w-32 max-w-full" />
          </div>
          {!compact && (
            <>
              <Skeleton className="hidden h-4 w-28 sm:block" />
              <Skeleton className="hidden h-4 w-24 lg:block" />
            </>
          )}
          <Skeleton className="h-9 w-20" />
        </div>
      ))}
    </div>
  );
}

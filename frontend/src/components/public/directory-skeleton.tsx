import { Skeleton } from "@/components/ui/skeleton";

export function DirectorySkeleton({
  kind,
  filters = false,
}: {
  kind: "projects" | "sponsors" | "tracks";
  filters?: boolean;
}) {
  return (
    <div aria-busy="true" aria-label={`Loading ${kind}`} className="space-y-8">
      {filters && <Skeleton className="h-11 w-full" />}
      <div className={kind === "tracks" ? "space-y-4" : "panel-grid"}>
        {Array.from({ length: kind === "tracks" ? 4 : 6 }, (_, i) => (
          <div
            key={i}
            className={
              kind === "tracks"
                ? "public-panel glass-surface space-y-3"
                : kind === "sponsors"
                  ? "glass-surface public-panel space-y-6"
                  : "space-y-4 pb-6"
            }
          >
            {kind === "projects" && (
              <Skeleton className="aspect-video w-full" />
            )}
            <div className="flex items-center gap-3">
              {kind === "sponsors" && <Skeleton className="size-12 shrink-0" />}
              <Skeleton className="h-6 w-3/5 max-w-60" />
            </div>
            <Skeleton className="h-4 w-4/5 max-w-lg" />
            {kind !== "tracks" && <Skeleton className="h-4 w-1/3" />}
          </div>
        ))}
      </div>
    </div>
  );
}

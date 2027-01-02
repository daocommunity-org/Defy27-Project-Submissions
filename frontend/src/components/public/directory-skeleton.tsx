import { Skeleton } from "@/components/ui/skeleton";
import styles from "./directory.module.css";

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
      <div
        className={
          kind === "projects"
            ? "panel-grid"
            : kind === "sponsors"
              ? styles.sponsors
              : styles.results
        }
      >
        {Array.from({ length: kind === "tracks" ? 4 : 6 }, (_, i) =>
          kind === "projects" ? (
            <div key={i} className="space-y-4 pb-6">
              <Skeleton className="aspect-video w-full" />
              <Skeleton className="h-6 w-3/5 max-w-60" />
              <Skeleton className="h-4 w-4/5 max-w-lg" />
              <Skeleton className="h-4 w-1/3" />
            </div>
          ) : kind === "sponsors" ? (
            <div key={i} className={styles.partner}>
              <div className="flex items-center gap-4">
                <Skeleton className="size-12 rounded-full sm:size-14" />
                <Skeleton className="h-6 w-36" />
              </div>
              <Skeleton className="h-4 w-1/4 max-w-40" />
            </div>
          ) : (
            <div key={i} className={styles.entry}>
              <div className={styles.track}>
                <div className={styles.trackIdentity}>
                  <Skeleton className="size-12 shrink-0 rounded-full sm:size-14" />
                  <div className="flex-1 space-y-3">
                    <Skeleton className="h-6 w-3/5 max-w-60" />
                    <Skeleton className="h-4 w-1/3" />
                  </div>
                </div>
                <Skeleton className="h-4 w-14" />
              </div>
            </div>
          ),
        )}
      </div>
    </div>
  );
}

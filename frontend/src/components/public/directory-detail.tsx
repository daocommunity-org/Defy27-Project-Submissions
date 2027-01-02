import type { ReactNode } from "react";
import Link from "next/link";
import { ChevronLeft } from "lucide-react";
import { Skeleton } from "@/components/ui/skeleton";
import styles from "./directory.module.css";

export function DirectoryDetail({
  section,
  pending,
  children,
}: {
  section: "sponsors" | "tracks";
  pending: boolean;
  children: ReactNode;
}) {
  return (
    <main className={`public-width ${styles.page} ${styles.profile}`}>
      <Link href={`/${section}`} className={styles.back}>
        <ChevronLeft className="size-4" aria-hidden />
        All {section}
      </Link>
      {pending ? (
        <div aria-busy="true" aria-label="Loading details">
          <div className="flex items-center gap-5">
            {section === "sponsors" && (
              <Skeleton className="size-20 shrink-0" />
            )}
            <Skeleton className="h-14 w-2/3 max-w-lg" />
          </div>
          <Skeleton className="mt-5 h-8 w-48" />
          <div className={styles.detail}>
            <div className="space-y-5">
              <Skeleton className="h-7 w-44" />
              <Skeleton className="h-5 w-full" />
              <Skeleton className="h-5 w-5/6" />
              <Skeleton className="h-5 w-2/3" />
            </div>
            <Skeleton className="h-32 w-full" />
          </div>
        </div>
      ) : (
        children
      )}
    </main>
  );
}

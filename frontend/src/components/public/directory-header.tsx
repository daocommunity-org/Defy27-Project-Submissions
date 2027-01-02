import type { ReactNode } from "react";
import { Skeleton } from "@/components/ui/skeleton";
import { DirectorySearch } from "./directory-controls";
import styles from "./directory.module.css";

export function DirectoryHeader({
  title,
  kind,
  count,
  search,
  onSearch,
  children,
}: {
  title: string;
  kind: "tracks" | "sponsors";
  count?: number;
  search: string;
  onSearch: (value: string) => void;
  children?: ReactNode;
}) {
  return (
    <header className={styles.directoryHead}>
      <div className={styles.headline}>
        <h1>{title}</h1>
        <span role="status" className={styles.count}>
          {count === undefined ? (
            <Skeleton className="h-5 w-6" />
          ) : (
            <>
              {count}
              <span className="sr-only">
                {" "}
                {count === 1 ? kind.slice(0, -1) : kind}
              </span>
            </>
          )}
        </span>
      </div>
      <div className={styles.tools}>
        {children}
        <DirectorySearch
          label={
            kind === "tracks" ? "Search tracks or sponsors" : "Search sponsors"
          }
          value={search}
          onChange={onSearch}
        />
      </div>
    </header>
  );
}

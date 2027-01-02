"use client";
import Link from "next/link";
import { useState } from "react";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button } from "@/components/ui/button";
import { usePublicTracks } from "@/hooks/queries/use-tracks";
import { useDebouncedValue } from "@/hooks/use-debounced-value";
import type { TrackKind } from "@/types/api/tracks";
import { DirectoryHeader } from "./directory-header";
import { DirectorySkeleton } from "./directory-skeleton";
import { DirectoryEmpty, DirectoryError } from "./directory-controls";
import { SponsorMark } from "./sponsor-mark";
import styles from "./directory.module.css";

const categories = [
  ["ALL", "All tracks"],
  ["MAIN", "Main"],
  ["SPONSOR", "Sponsor"],
] as const;
export function PublicTracksView() {
  const [kind, setKind] = useState<TrackKind | "ALL">("ALL");
  const [search, setSearch] = useState("");
  const [page, setPage] = useState(1);
  const term = useDebouncedValue(search, 250).trim();
  const query = usePublicTracks({
    kind: kind === "ALL" ? undefined : kind,
    q: term || undefined,
    page,
    limit: 24,
  });
  const pending = query.isPending || query.isPlaceholderData;
  const total = query.data?.pagination.totalItems;
  const tracks = query.data?.items;

  function changeKind(next: TrackKind | "ALL") {
    setKind(next);
    setPage(1);
  }

  function changeSearch(value: string) {
    setSearch(value);
    setPage(1);
  }

  return (
    <main className={`public-width ${styles.page}`}>
      <DirectoryHeader
        kind="tracks"
        title="Tracks & prizes"
        count={pending ? undefined : (total ?? 0)}
        search={search}
        onSearch={changeSearch}
      >
        <div
          className={`track-switch ${styles.filters}`}
          role="group"
          aria-label="Track category"
        >
          {categories.map(([value, label]) => (
            <Button
              key={value}
              type="button"
              variant="ghost"
              size="sm"
              aria-pressed={value === kind}
              onClick={() => changeKind(value)}
            >
              {label}
            </Button>
          ))}
        </div>
      </DirectoryHeader>
      {pending ? (
        <DirectorySkeleton kind="tracks" />
      ) : query.error ? (
        <DirectoryError
          busy={query.isFetching}
          retry={() => void query.refetch()}
        />
      ) : (
        tracks && query.data && (
          <>
            {!tracks.length && (
              <DirectoryEmpty
                message={
                  term
                    ? "No tracks match your search"
                    : kind === "ALL"
                      ? "Tracks haven’t been announced yet"
                      : "No tracks in this category yet"
                }
                reset={
                  term || kind !== "ALL"
                    ? () => {
                        setSearch("");
                        setKind("ALL");
                        setPage(1);
                      }
                    : undefined
                }
              />
            )}
            {tracks.length > 0 && (
              <div className={styles.results}>
                {tracks.map((track) => (
                  <article key={track.id} className={styles.entry}>
                    <div className={styles.track}>
                      <div className={styles.trackIdentity}>
                        {track.sponsor ? (
                          <SponsorMark sponsor={track.sponsor} />
                        ) : (
                          track.kind === "MAIN" && (
                            <span
                              aria-hidden
                              className="size-12 shrink-0 bg-[url(/logo.png)] bg-contain bg-center bg-no-repeat sm:size-14"
                            />
                          )
                        )}
                        <div className="min-w-0">
                          <h2>
                            <Link
                              href={`/tracks/${encodeURIComponent(track.id)}`}
                            >
                              {track.name}
                            </Link>
                          </h2>
                          <p className="mt-1 text-sm font-normal text-muted-foreground">
                            {track.sponsor ? (
                              <Link
                                className="relative z-10 hover:text-primary"
                                href={`/sponsors/${encodeURIComponent(track.sponsor.id)}`}
                              >
                                {track.sponsor.name}
                              </Link>
                            ) : track.kind === "MAIN" ? (
                              "Main track"
                            ) : (
                              "Sponsor track"
                            )}
                          </p>
                        </div>
                      </div>
                      {track.prizes.length > 0 && (
                        <span className="whitespace-nowrap text-sm font-normal text-muted-foreground tabular-nums">
                          {track.prizes.length}{" "}
                          {track.prizes.length === 1 ? "prize" : "prizes"}
                        </span>
                      )}
                    </div>
                  </article>
                ))}
              </div>
            )}
            <PaginationBar
              pagination={query.data.pagination}
              disabled={query.isFetching}
              onPageChange={(next) => {
                setPage(next);
                window.scrollTo(0, 0);
              }}
            />
          </>
        )
      )}
    </main>
  );
}

"use client";
import { useState } from "react";
import Link from "next/link";

import { PaginationBar } from "@/components/layout/pagination-bar";
import { DirectoryHeader } from "./directory-header";
import { usePublicSponsors } from "@/hooks/queries/use-public-sponsors";
import { useDebouncedValue } from "@/hooks/use-debounced-value";

import { SponsorWebsite } from "./sponsor-website";
import { SponsorMark } from "./sponsor-mark";

import { DirectorySkeleton } from "./directory-skeleton";
import { DirectoryEmpty, DirectoryError } from "./directory-controls";
import styles from "./directory.module.css";

export function PublicSponsorsView() {
  const [search, setSearch] = useState("");
  const [page, setPage] = useState(1);
  const term = useDebouncedValue(search, 250).trim();
  const query = usePublicSponsors({ q: term || undefined, page, limit: 24 });
  const pending = query.isPending || query.isPlaceholderData;
  const total = query.data?.pagination.totalItems;
  function changeSearch(value: string) {
    setSearch(value);
    setPage(1);
  }
  return (
    <main className={`public-width ${styles.page}`}>
      <DirectoryHeader
        kind="sponsors"
        title="Sponsors"
        count={pending ? undefined : (total ?? 0)}
        search={search}
        onSearch={changeSearch}
      />
      {pending ? (
        <DirectorySkeleton kind="sponsors" />
      ) : query.error ? (
        <DirectoryError
          busy={query.isFetching}
          retry={() => void query.refetch()}
        />
      ) : (
        query.data && (
          <>
            {!query.data.items.length ? (
              <DirectoryEmpty
                message={
                  term
                    ? "No sponsors match your search"
                    : "Sponsors haven’t been announced yet"
                }
                reset={term ? () => changeSearch("") : undefined}
              />
            ) : (
              <div className={styles.sponsors}>
                {query.data.items.map((sponsor) => (
                  <article key={sponsor.id} className={styles.partner}>
                    <h2>
                      <Link
                        href={`/sponsors/${encodeURIComponent(sponsor.id)}`}
                      >
                        <SponsorMark sponsor={sponsor} />
                        {sponsor.name}
                      </Link>
                    </h2>
                    <SponsorWebsite website={sponsor.websiteUrl} />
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

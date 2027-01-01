"use client";

import { useState } from "react";
import Link from "next/link";
import { Globe, Loader2, Search, X } from "lucide-react";

import { DirectorySkeleton } from "./directory-skeleton";
import { PublicHeading } from "./public-heading";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";

import { usePublicSponsors } from "@/hooks/queries/use-public-sponsors";
import { useDebouncedValue } from "@/hooks/use-debounced-value";
import { safeExternalUrl } from "@/lib/url";

export function PublicSponsorsView() {
  const [search, setSearch] = useState("");
  const [page, setPage] = useState(1);
  const [failedLogos, setFailedLogos] = useState<Set<string>>(() => new Set());

  const debouncedSearch = useDebouncedValue(search, 250);
  const sponsorsQuery = usePublicSponsors({
    q: debouncedSearch.trim() || undefined,
    page,
    limit: 24,
  });

  const markLogoFailed = (url: string) => {
    setFailedLogos((prev) => {
      if (prev.has(url)) return prev;
      const next = new Set(prev);
      next.add(url);
      return next;
    });
  };

  return (
    <div>
      <PublicHeading
        title="Sponsors"
        description="Organizations supporting Defy '27 with tracks and prizes"
      />

      <main className="public-width space-y-6 pt-9 pb-16">
        <div className="flex flex-wrap items-center gap-3">
          <div className="relative w-full max-w-sm">
            <Search
              className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <Input
              value={search}
              maxLength={200}
              aria-label="Search sponsors"
              placeholder="Search sponsors"
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              className="pl-9"
            />
          </div>

          {search.trim() && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={() => {
                setSearch("");
                setPage(1);
              }}
              className="text-muted-foreground hover:text-foreground"
            >
              <X className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Clear</span>
            </Button>
          )}
        </div>

        {(sponsorsQuery.isPending || sponsorsQuery.isPlaceholderData) && (
          <DirectorySkeleton kind="sponsors" />
        )}

        {!sponsorsQuery.isPending && sponsorsQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {sponsorsQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={sponsorsQuery.isFetching}
              aria-busy={sponsorsQuery.isFetching}
              onClick={() => void sponsorsQuery.refetch()}
            >
              {sponsorsQuery.isFetching && (
                <Loader2
                  className="size-4 animate-spin"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
              )}
              <span>Retry</span>
            </Button>
          </div>
        )}

        {sponsorsQuery.data && !sponsorsQuery.isPlaceholderData && (
          <>
            {sponsorsQuery.data.items.length === 0 ? (
              <div className="py-14 text-center text-sm text-muted-foreground">
                {search.trim()
                  ? "No sponsors match your search"
                  : "Sponsors will appear here once announced"}
              </div>
            ) : (
              <div className="panel-grid">
                {sponsorsQuery.data.items.map((sponsor) => {
                  const safeLogo = safeExternalUrl(sponsor.logoUrl);
                  const safeWebsite = safeExternalUrl(sponsor.websiteUrl);
                  return (
                    <article
                      key={sponsor.id}
                      className="glass-surface public-panel flex min-w-0 flex-col justify-between gap-8"
                    >
                      <div className="space-y-3">
                        <div className="flex items-center gap-3">
                          {safeLogo && !failedLogos.has(safeLogo) ? (
                            /* eslint-disable-next-line @next/next/no-img-element */
                            <img
                              src={safeLogo}
                              alt={sponsor.name}
                              referrerPolicy="no-referrer"
                              onError={() => markLogoFailed(safeLogo)}
                              className="size-14 shrink-0 rounded-2xl bg-foreground object-contain p-1.5"
                            />
                          ) : (
                            <span
                              aria-hidden="true"
                              className="grid size-12 shrink-0 place-items-center rounded-xl bg-secondary text-xl font-medium text-primary"
                            >
                              {sponsor.name.slice(0, 1)}
                            </span>
                          )}
                          <h2 className="truncate text-xl font-medium tracking-tight text-foreground">
                            <Link
                              href={`/sponsors/${encodeURIComponent(sponsor.id)}`}
                              className="transition-colors hover:text-primary"
                            >
                              {sponsor.name}
                            </Link>
                          </h2>
                        </div>
                        {sponsor.description && (
                          <p className="line-clamp-3 text-sm leading-relaxed text-muted-foreground">
                            {sponsor.description}
                          </p>
                        )}
                      </div>

                      <div className="flex items-center justify-between gap-3 pt-1 text-sm">
                        {safeWebsite ? (
                          <a
                            href={safeWebsite}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="inline-flex items-center gap-1 text-muted-foreground transition-colors hover:text-primary"
                          >
                            <span>Website</span>
                            <Globe
                              className="size-3.5"
                              strokeWidth={1.5}
                              aria-hidden="true"
                            />
                          </a>
                        ) : (
                          <span />
                        )}

                        <Link
                          href={`/sponsors/${encodeURIComponent(sponsor.id)}`}
                          className="public-action compact-action action-glass"
                        >
                          <span>View tracks</span>
                        </Link>
                      </div>
                    </article>
                  );
                })}
              </div>
            )}

            <PaginationBar
              pagination={sponsorsQuery.data.pagination}
              onPageChange={setPage}
              disabled={sponsorsQuery.isFetching}
            />
          </>
        )}
      </main>
    </div>
  );
}

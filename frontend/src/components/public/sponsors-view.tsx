"use client";

import { useState } from "react";
import Link from "next/link";
import { ArrowRight, ExternalLink, Loader2, Search, X } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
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
      <PageHeader
        index="03"
        title="Sponsors"
        description="Organizations supporting Defy '27 with tracks and prizes"
      />

      <main className="w-full space-y-6 px-6 py-8 sm:px-8">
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

        {sponsorsQuery.isPending && (
          <div
            className="grid gap-8 border-t border-border pt-8 sm:grid-cols-2 lg:grid-cols-3"
            aria-busy="true"
            aria-label="Loading sponsors"
          >
            {[0, 1, 2, 3, 4, 5].map((i) => (
              <Skeleton key={i} className="h-32 w-full rounded-sm bg-card" />
            ))}
          </div>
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

        {sponsorsQuery.data && (
          <>
            {sponsorsQuery.data.items.length === 0 ? (
              <div className="border-t border-border py-14 text-center text-sm text-muted-foreground">
                No sponsors match your search
              </div>
            ) : (
              <div className="grid gap-x-8 gap-y-8 border-t border-border pt-8 sm:grid-cols-2 lg:grid-cols-3">
                {sponsorsQuery.data.items.map((sponsor) => {
                  const safeLogo = safeExternalUrl(sponsor.logoUrl);
                  const safeWebsite = safeExternalUrl(sponsor.websiteUrl);
                  return (
                    <article
                      key={sponsor.id}
                      className="flex flex-col justify-between gap-4 border-b border-border pb-6"
                    >
                      <div className="space-y-3">
                        <div className="flex items-center gap-3">
                          {safeLogo && !failedLogos.has(safeLogo) && (
                            /* eslint-disable-next-line @next/next/no-img-element */
                            <img
                              src={safeLogo}
                              alt={sponsor.name}
                              referrerPolicy="no-referrer"
                              onError={() => markLogoFailed(safeLogo)}
                              className="size-10 shrink-0 rounded-sm border border-border object-cover"
                            />
                          )}
                          <h2 className="truncate text-base font-medium text-foreground">
                            <Link
                              href={`/sponsors/${encodeURIComponent(sponsor.id)}`}
                              className="transition-colors hover:text-primary"
                            >
                              {sponsor.name}
                            </Link>
                          </h2>
                        </div>
                        {sponsor.description && (
                          <p className="line-clamp-3 text-xs leading-relaxed text-muted-foreground">
                            {sponsor.description}
                          </p>
                        )}
                      </div>

                      <div className="flex items-center justify-between gap-3 pt-1 text-xs">
                        {safeWebsite ? (
                          <a
                            href={safeWebsite}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="inline-flex items-center gap-1 text-muted-foreground transition-colors hover:text-primary"
                          >
                            <span>Website</span>
                            <ExternalLink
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
                          className="inline-flex items-center gap-1 font-medium text-foreground transition-colors hover:text-primary"
                        >
                          <span>View tracks</span>
                          <ArrowRight
                            className="size-3.5"
                            strokeWidth={1.5}
                            aria-hidden="true"
                          />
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

"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { usePathname, useRouter, useSearchParams } from "next/navigation";
import { ArrowRight, Loader2, Lock, Search, Trophy, X } from "lucide-react";

import { SELECT_CLASS } from "@/components/admin/form-styles";
import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button, buttonVariants } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { useEvent } from "@/hooks/queries/use-event";
import { useShowcaseProjects } from "@/hooks/queries/use-showcase";
import { useTracks } from "@/hooks/queries/use-tracks";
import { useDebouncedValue } from "@/hooks/use-debounced-value";
import { useServerClock } from "@/hooks/use-server-clock";
import { formatCountdown, formatEventDate } from "@/lib/event-format";
import { safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";

const UUID_RE =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

function parsePageParam(value: string | null): number {
  const parsed = Number.parseInt(value ?? "", 10);
  return Number.isFinite(parsed) && parsed >= 1 ? parsed : 1;
}

export function ShowcaseView() {
  const router = useRouter();
  const pathname = usePathname();
  const searchParams = useSearchParams();

  const rawMainTrackId = searchParams.get("mainTrackId")?.trim() ?? "";
  const rawSponsorTrackId = searchParams.get("sponsorTrackId")?.trim() ?? "";
  const mainTrackId = UUID_RE.test(rawMainTrackId) ? rawMainTrackId : "";
  const sponsorTrackId = UUID_RE.test(rawSponsorTrackId)
    ? rawSponsorTrackId
    : "";
  const winnersOnly = searchParams.get("winnersOnly") === "true";
  const page = parsePageParam(searchParams.get("page"));

  const [search, setSearch] = useState("");
  const [chain, setChain] = useState("");
  const [failedImages, setFailedImages] = useState<Set<string>>(() => new Set());

  const debouncedSearch = useDebouncedValue(search, 250);
  const debouncedChain = useDebouncedValue(chain, 250);

  const eventQuery = useEvent();
  const event = eventQuery.data ?? null;
  const showcaseOpen = Boolean(event?.showcaseOpen);

  const mainTracksQuery = useTracks("MAIN", showcaseOpen);
  const sponsorTracksQuery = useTracks("SPONSOR", showcaseOpen);
  const nowMs = useServerClock(event?.serverNow);

  const projectsQuery = useShowcaseProjects(
    {
      q: debouncedSearch.trim() || undefined,
      mainTrackId: mainTrackId || undefined,
      sponsorTrackId: sponsorTrackId || undefined,
      chain: debouncedChain.trim() || undefined,
      winnersOnly: winnersOnly || undefined,
      page,
      limit: 24,
    },
    showcaseOpen,
  );

  const lockedByApi = projectsQuery.error?.status === 403;
  const refetchedLockRef = useRef(false);
  useEffect(() => {
    if (lockedByApi && !refetchedLockRef.current) {
      refetchedLockRef.current = true;
      void eventQuery.refetch();
    } else if (!lockedByApi) {
      refetchedLockRef.current = false;
    }
  }, [lockedByApi, eventQuery]);

  const remainingMs =
    event && !event.showcaseOpen && nowMs !== null
      ? Math.max(0, Date.parse(event.showcaseReleaseAt) - nowMs)
      : null;

  const refetchedReleaseRef = useRef<string | null>(null);
  useEffect(() => {
    if (
      event &&
      !event.showcaseOpen &&
      remainingMs === 0 &&
      refetchedReleaseRef.current !== event.showcaseReleaseAt
    ) {
      refetchedReleaseRef.current = event.showcaseReleaseAt;
      void eventQuery.refetch();
    }
  }, [event, remainingMs, eventQuery]);

  const updateUrlParams = (patch: {
    mainTrackId?: string;
    sponsorTrackId?: string;
    winnersOnly?: boolean;
    page?: number;
  }) => {
    const next = new URLSearchParams(searchParams.toString());
    if ("mainTrackId" in patch) {
      if (patch.mainTrackId) next.set("mainTrackId", patch.mainTrackId);
      else next.delete("mainTrackId");
    }
    if ("sponsorTrackId" in patch) {
      if (patch.sponsorTrackId)
        next.set("sponsorTrackId", patch.sponsorTrackId);
      else next.delete("sponsorTrackId");
    }
    if ("winnersOnly" in patch) {
      if (patch.winnersOnly) next.set("winnersOnly", "true");
      else next.delete("winnersOnly");
    }
    if ("page" in patch) {
      if (patch.page && patch.page > 1) next.set("page", String(patch.page));
      else next.delete("page");
    } else {
      next.delete("page");
    }
    const qs = next.toString();
    router.replace(qs ? `${pathname}?${qs}` : pathname, { scroll: false });
  };

  const hasActiveFilters = Boolean(
    search.trim() ||
      chain.trim() ||
      rawMainTrackId ||
      rawSponsorTrackId ||
      winnersOnly,
  );

  const clearFilters = () => {
    setSearch("");
    setChain("");
    router.replace(pathname, { scroll: false });
  };

  const markImageFailed = (url: string) => {
    setFailedImages((prev) => {
      if (prev.has(url)) return prev;
      const next = new Set(prev);
      next.add(url);
      return next;
    });
  };

  const showLocked =
    (!eventQuery.isPending && !eventQuery.error && !showcaseOpen) ||
    lockedByApi;

  return (
    <div>
      <PageHeader
        index="01"
        title="Project showcase"
        description="Submitted projects and prize winners from Defy '27"
      />

      <main className="w-full space-y-8 px-6 py-8 sm:px-8">
        {eventQuery.isPending && (
          <div className="space-y-6" aria-busy="true" aria-label="Loading showcase">
            <Skeleton className="h-10 w-full rounded-sm bg-card" />
            <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
              {[0, 1, 2, 3, 4, 5].map((i) => (
                <Skeleton key={i} className="h-64 w-full rounded-sm bg-card" />
              ))}
            </div>
          </div>
        )}

        {!eventQuery.isPending && eventQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {eventQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={eventQuery.isFetching}
              aria-busy={eventQuery.isFetching}
              onClick={() => void eventQuery.refetch()}
            >
              {eventQuery.isFetching && (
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

        {showLocked && (
          <section className="max-w-xl space-y-5 border-b border-border pb-10">
            <div className="inline-flex items-center gap-2 font-mono text-xs text-muted-foreground">
              <Lock className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
              <span>Showcase locked</span>
            </div>
            <h2 className="text-2xl font-medium text-foreground">
              Projects will appear here after judging
            </h2>
            {event ? (
              <div className="space-y-1">
                <p className="text-sm text-muted-foreground">
                  Public showcase opens on{" "}
                  <span className="font-mono text-foreground tabular-nums">
                    {formatEventDate(event.showcaseReleaseAt, event.timezone)}
                  </span>
                </p>
                {remainingMs !== null && !lockedByApi && (
                  <p className="font-mono text-2xl font-medium text-primary tabular-nums">
                    {formatCountdown(remainingMs)}
                  </p>
                )}
              </div>
            ) : (
              <p className="text-sm text-muted-foreground">
                The showcase release schedule has not been published yet.
              </p>
            )}
            <div className="flex flex-wrap gap-3 pt-2">
              <Link
                href="/tracks"
                className={cn(buttonVariants({ variant: "outline" }))}
              >
                <span>Browse tracks</span>
              </Link>
              <Link
                href="/sponsors"
                className={cn(buttonVariants({ variant: "ghost" }))}
              >
                <span>View sponsors</span>
              </Link>
            </div>
          </section>
        )}

        {showcaseOpen && !lockedByApi && (
          <>
            <div className="flex flex-wrap items-center gap-3">
              <div className="relative w-full max-w-xs">
                <Search
                  className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
                  strokeWidth={1.5}
                  aria-hidden="true"
                />
                <Input
                  value={search}
                  maxLength={200}
                  aria-label="Search project or team"
                  placeholder="Search project or team"
                  onChange={(e) => {
                    setSearch(e.target.value);
                    if (page > 1) updateUrlParams({ page: 1 });
                  }}
                  className="pl-9"
                />
              </div>

              <select
                aria-label="Filter by main track"
                value={mainTrackId}
                onChange={(e) =>
                  updateUrlParams({ mainTrackId: e.target.value })
                }
                className={SELECT_CLASS}
              >
                <option value="">All main tracks</option>
                {(mainTracksQuery.data?.items ?? []).map((track) => (
                  <option key={track.id} value={track.id}>
                    {track.name}
                  </option>
                ))}
              </select>

              <select
                aria-label="Filter by winning sponsor track"
                value={sponsorTrackId}
                onChange={(e) =>
                  updateUrlParams({ sponsorTrackId: e.target.value })
                }
                className={SELECT_CLASS}
              >
                <option value="">All sponsor tracks</option>
                {(sponsorTracksQuery.data?.items ?? []).map((track) => (
                  <option key={track.id} value={track.id}>
                    {track.name} (winners)
                  </option>
                ))}
              </select>

              <Input
                value={chain}
                maxLength={60}
                aria-label="Filter by chain"
                placeholder="Chain (e.g. Base)"
                onChange={(e) => {
                  setChain(e.target.value);
                  if (page > 1) updateUrlParams({ page: 1 });
                }}
                className="w-40"
              />

              <Button
                type="button"
                variant={winnersOnly ? "default" : "outline"}
                aria-pressed={winnersOnly}
                onClick={() => updateUrlParams({ winnersOnly: !winnersOnly })}
              >
                <Trophy className="size-4" strokeWidth={1.5} aria-hidden="true" />
                <span>Winners only</span>
              </Button>

              {hasActiveFilters && (
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  onClick={clearFilters}
                  className="text-muted-foreground hover:text-foreground"
                >
                  <X className="size-4" strokeWidth={1.5} aria-hidden="true" />
                  <span>Clear</span>
                </Button>
              )}
            </div>

            {projectsQuery.isPending && (
              <div
                className="grid gap-8 border-t border-border pt-8 sm:grid-cols-2 lg:grid-cols-3"
                aria-busy="true"
                aria-label="Loading showcase projects"
              >
                {[0, 1, 2, 3, 4, 5].map((i) => (
                  <Skeleton key={i} className="h-64 w-full rounded-sm bg-card" />
                ))}
              </div>
            )}

            {!projectsQuery.isPending && projectsQuery.error && (
              <div
                role="alert"
                className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
              >
                <p className="text-sm text-destructive">
                  {projectsQuery.error.message}
                </p>
                {projectsQuery.error.status !== 400 &&
                  projectsQuery.error.status !== 422 && (
                    <Button
                      variant="outline"
                      disabled={projectsQuery.isFetching}
                      aria-busy={projectsQuery.isFetching}
                      onClick={() => void projectsQuery.refetch()}
                    >
                      {projectsQuery.isFetching && (
                        <Loader2
                          className="size-4 animate-spin"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                      )}
                      <span>Retry</span>
                    </Button>
                  )}
              </div>
            )}

            {projectsQuery.data && (
              <>
                {projectsQuery.data.items.length === 0 ? (
                  <div className="border-t border-border py-14 text-center text-sm text-muted-foreground">
                    No submitted projects match these filters
                  </div>
                ) : (
                  <div className="grid gap-x-8 gap-y-10 border-t border-border pt-8 sm:grid-cols-2 lg:grid-cols-3">
                    {projectsQuery.data.items.map((project) => {
                      const safeCover = safeExternalUrl(project.coverImageUrl);
                      const safeLogo = safeExternalUrl(project.logoUrl);
                      const showCover =
                        safeCover && !failedImages.has(safeCover);
                      const showLogo = safeLogo && !failedImages.has(safeLogo);

                      return (
                        <article
                          key={project.id}
                          className="group flex flex-col border-b border-border pb-6"
                        >
                          <Link
                            href={`/showcase/${encodeURIComponent(project.slug)}`}
                            className="flex flex-1 flex-col gap-4"
                          >
                            {showCover ? (
                              /* eslint-disable-next-line @next/next/no-img-element */
                              <img
                                src={safeCover}
                                alt={project.name ?? "Project cover"}
                                referrerPolicy="no-referrer"
                                onError={() => markImageFailed(safeCover)}
                                className="aspect-video w-full rounded-sm border border-border object-cover"
                              />
                            ) : (
                              <div className="flex aspect-video w-full items-center justify-center rounded-sm border border-border bg-card font-mono text-xs text-muted-foreground">
                                {project.mainTrack?.name ?? "Defy '27"}
                              </div>
                            )}

                            <div className="flex flex-1 flex-col gap-2">
                              <div className="flex items-start justify-between gap-3">
                                <div className="flex min-w-0 items-center gap-2.5">
                                  {showLogo && (
                                    /* eslint-disable-next-line @next/next/no-img-element */
                                    <img
                                      src={safeLogo}
                                      alt=""
                                      referrerPolicy="no-referrer"
                                      onError={() => markImageFailed(safeLogo)}
                                      className="size-7 shrink-0 rounded-sm border border-border object-cover"
                                    />
                                  )}
                                  <h2 className="truncate text-base font-medium text-foreground transition-colors group-hover:text-primary">
                                    {project.name?.trim() || "Untitled project"}
                                  </h2>
                                </div>
                                {project.awards.length > 0 && (
                                  <span className="inline-flex shrink-0 items-center gap-1 font-mono text-xs text-primary tabular-nums">
                                    <Trophy
                                      className="size-3.5"
                                      strokeWidth={1.5}
                                      aria-hidden="true"
                                    />
                                    <span>{project.awards.length}</span>
                                  </span>
                                )}
                              </div>

                              {project.tagline && (
                                <p className="line-clamp-2 text-xs leading-relaxed text-muted-foreground">
                                  {project.tagline}
                                </p>
                              )}

                              <div className="mt-auto flex flex-wrap items-center justify-between gap-2 pt-3 text-xs text-muted-foreground">
                                <span className="truncate">
                                  {project.teamName}
                                </span>
                                <span className="inline-flex items-center gap-1 font-mono text-foreground transition-colors group-hover:text-primary">
                                  <span>View</span>
                                  <ArrowRight
                                    className="size-3.5"
                                    strokeWidth={1.5}
                                    aria-hidden="true"
                                  />
                                </span>
                              </div>
                            </div>
                          </Link>
                        </article>
                      );
                    })}
                  </div>
                )}

                <PaginationBar
                  pagination={projectsQuery.data.pagination}
                  onPageChange={(nextPage) => updateUrlParams({ page: nextPage })}
                  disabled={projectsQuery.isFetching}
                />
              </>
            )}
          </>
        )}
      </main>
    </div>
  );
}

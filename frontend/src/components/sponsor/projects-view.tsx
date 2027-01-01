"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  notFound,
  usePathname,
  useRouter,
  useSearchParams,
} from "next/navigation";
import { Download, Loader2, Search, Trophy, X } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { SimpleSelect } from "@/components/ui/simple-select";
import { Skeleton } from "@/components/ui/skeleton";
import { useDownloadSponsorProjectsCsv } from "@/hooks/mutations/use-sponsor-export-mutation";
import { useSponsorProjects } from "@/hooks/queries/use-sponsor-projects";
import { useSponsorStats } from "@/hooks/queries/use-sponsor-stats";
import { useTracks } from "@/hooks/queries/use-tracks";
import { safeExternalUrl } from "@/lib/url";

type ScopeFilter = "ALL" | "APPLIED" | "NOT_APPLIED";

function parseScopeFilter(value: string | null): ScopeFilter {
  if (value === "true" || value === "APPLIED") return "APPLIED";
  if (value === "false" || value === "NOT_APPLIED") return "NOT_APPLIED";
  return "ALL";
}

function useDebouncedValue(value: string, delayMs: number): string {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = window.setTimeout(() => setDebounced(value), delayMs);
    return () => window.clearTimeout(timer);
  }, [value, delayMs]);
  return debounced;
}

export function SponsorProjectsView() {
  const router = useRouter();
  const pathname = usePathname();
  const searchParams = useSearchParams();

  // URL-backed filters stay synced on client-side navigation and page refresh.
  const urlTrackId = searchParams.get("trackId")?.trim() ?? "";
  const scopeFilter = parseScopeFilter(searchParams.get("appliedToUs"));
  const mainTrackId = searchParams.get("mainTrackId")?.trim() ?? "";

  const [search, setSearch] = useState("");
  const [chain, setChain] = useState("");
  const [page, setPage] = useState(1);
  const [failedImages, setFailedImages] = useState<Set<string>>(
    () => new Set(),
  );

  const debouncedSearch = useDebouncedValue(search, 250);
  const debouncedChain = useDebouncedValue(chain, 250);

  const statsQuery = useSponsorStats();
  const mainTracksQuery = useTracks("MAIN");
  const exportMutation = useDownloadSponsorProjectsCsv();

  const ownTracks = statsQuery.data?.tracks ?? [];
  const mainTracks = mainTracksQuery.data?.items ?? [];

  // Only pass trackId once verified against this sponsor's own tracks (prevents hidden filters & 400/403 loops).
  const isTrackVerified = Boolean(
    urlTrackId &&
      statsQuery.data &&
      ownTracks.some((track) => track.trackId === urlTrackId),
  );
  const hasInvalidUrlTrack = Boolean(
    urlTrackId && statsQuery.data && !isTrackVerified,
  );
  const effectiveTrackId = isTrackVerified ? urlTrackId : undefined;

  const appliedToUs =
    scopeFilter === "ALL" ? undefined : scopeFilter === "APPLIED";

  const activeFilters = {
    q: debouncedSearch.trim() || undefined,
    appliedToUs,
    trackId: effectiveTrackId,
    mainTrackId: mainTrackId || undefined,
    chain: debouncedChain.trim() || undefined,
  };

  const projectsQuery = useSponsorProjects({
    ...activeFilters,
    page,
    limit: 25,
  });

  useEffect(() => {
    if (
      projectsQuery.error?.status === 401 ||
      statsQuery.error?.status === 401 ||
      exportMutation.error?.status === 401
    ) {
      router.replace("/login");
    }
  }, [
    projectsQuery.error?.status,
    statsQuery.error?.status,
    exportMutation.error?.status,
    router,
  ]);

  if (
    projectsQuery.error?.status === 403 ||
    statsQuery.error?.status === 403 ||
    exportMutation.error?.status === 403
  ) {
    notFound();
  }

  const updateUrlParams = (patch: {
    trackId?: string;
    appliedToUs?: ScopeFilter;
    mainTrackId?: string;
  }) => {
    const next = new URLSearchParams(searchParams.toString());
    if ("trackId" in patch) {
      if (patch.trackId) next.set("trackId", patch.trackId);
      else next.delete("trackId");
    }
    if ("appliedToUs" in patch) {
      if (patch.appliedToUs === "APPLIED") next.set("appliedToUs", "true");
      else if (patch.appliedToUs === "NOT_APPLIED")
        next.set("appliedToUs", "false");
      else next.delete("appliedToUs");
    }
    if ("mainTrackId" in patch) {
      if (patch.mainTrackId) next.set("mainTrackId", patch.mainTrackId);
      else next.delete("mainTrackId");
    }
    const qs = next.toString();
    router.replace(qs ? `${pathname}?${qs}` : pathname, { scroll: false });
    setPage(1);
  };

  const hasActiveFilters = Boolean(
    search.trim() ||
      scopeFilter !== "ALL" ||
      urlTrackId ||
      mainTrackId ||
      chain.trim(),
  );

  const clearFilters = () => {
    setSearch("");
    setChain("");
    setPage(1);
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

  return (
    <div>
      <PageHeader
        title="Submitted projects"
        description="Review submissions and filter by track or team"
        actions={
          <Button
            type="button"
            variant="outline"
            disabled={exportMutation.isPending || hasInvalidUrlTrack}
            aria-busy={exportMutation.isPending}
            onClick={() => exportMutation.mutate(activeFilters)}
          >
            {exportMutation.isPending ? (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            ) : (
              <Download
                className="size-4"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Export CSV</span>
          </Button>
        }
      />

      <main className="w-full space-y-8">
        <div className="project-filters grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-[1.5fr_1fr_1fr_1fr_0.9fr_auto]">
          <div className="relative min-w-0 sm:col-span-2 lg:col-span-1">
            <Search
              className="pointer-events-none absolute left-3.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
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
                setPage(1);
              }}
              className="pl-10"
            />
          </div>

          <SimpleSelect
            ariaLabel="Filter by sponsor application status"
            value={scopeFilter}
            onValueChange={(value) =>
              updateUrlParams({ appliedToUs: parseScopeFilter(value) })
            }
            options={[
              { value: "ALL", label: "All submitted" },
              { value: "APPLIED", label: "Applied to us" },
              { value: "NOT_APPLIED", label: "Other projects" },
            ]}
          />

          {statsQuery.isPending ? (
            <Skeleton
              className="h-11 w-full rounded-xl"
              aria-busy="true"
              aria-label="Loading your sponsor track options"
            />
          ) : (
            <SimpleSelect
              ariaLabel="Filter by your sponsor track"
              value={effectiveTrackId ?? "ALL"}
              onValueChange={(value) =>
                updateUrlParams({ trackId: value === "ALL" ? "" : value })
              }
              options={[
                { value: "ALL", label: "All your tracks" },
                ...ownTracks.map((track) => ({
                  value: track.trackId,
                  label: track.trackName,
                })),
              ]}
            />
          )}

          {mainTracksQuery.isPending ? (
            <Skeleton
              className="h-11 w-full rounded-xl"
              aria-busy="true"
              aria-label="Loading main track options"
            />
          ) : (
            <SimpleSelect
              ariaLabel="Filter by main track"
              value={mainTrackId || "ALL"}
              onValueChange={(value) =>
                updateUrlParams({ mainTrackId: value === "ALL" ? "" : value })
              }
              options={[
                { value: "ALL", label: "All main tracks" },
                ...mainTracks.map((track) => ({
                  value: track.id,
                  label: track.name,
                })),
              ]}
            />
          )}

          <Input
            value={chain}
            maxLength={60}
            aria-label="Filter by chain"
            placeholder="Chain"
            onChange={(e) => {
              setChain(e.target.value);
              setPage(1);
            }}
            className="w-full"
          />

          {hasActiveFilters && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={clearFilters}
              className="w-fit text-muted-foreground hover:text-foreground"
            >
              <X className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Clear</span>
            </Button>
          )}
        </div>

        {hasInvalidUrlTrack && (
          <p role="alert" className="text-xs text-warning">
            The track in the URL does not belong to your organization and was
            ignored
          </p>
        )}

        {(statsQuery.error || mainTracksQuery.error) && (
          <p role="alert" className="text-xs text-destructive">
            {statsQuery.error?.message ?? mainTracksQuery.error?.message}
          </p>
        )}

        {exportMutation.error && (
          <p role="alert" className="text-sm text-destructive">
            {exportMutation.error.message}
          </p>
        )}

        {exportMutation.data?.truncated && (
          <p className="text-xs text-warning">
            Export was truncated at the server row limit
          </p>
        )}

        {(projectsQuery.isPending || projectsQuery.isPlaceholderData) && (
          <div
            className="grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-3"
            aria-busy="true"
            aria-label="Loading projects"
          >
            {[0, 1, 2, 3, 4, 5].map((item) => (
              <div key={item} className="glass-surface overflow-hidden rounded-2xl">
                <Skeleton className="aspect-video w-full rounded-none" />
                <div className="space-y-3 p-5">
                  <Skeleton className="h-5 w-2/5" />
                  <Skeleton className="h-4 w-full" />
                  <Skeleton className="h-4 w-3/4" />
                </div>
              </div>
            ))}
          </div>
        )}

        {!projectsQuery.isPending && projectsQuery.error && (
          <div
            role="alert"
            className="glass-surface flex flex-col gap-3 rounded-2xl border-destructive/40 p-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {projectsQuery.error.message}
            </p>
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
          </div>
        )}

        {projectsQuery.data && !projectsQuery.isPlaceholderData && (
          <>
            {projectsQuery.data.items.length === 0 ? (
              <div className="glass-surface rounded-2xl py-16 text-center text-sm text-muted-foreground">
                {hasActiveFilters
                  ? "No projects match these filters"
                  : "Submitted projects will appear here"}
              </div>
            ) : (
              <div className="grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-3">
                {projectsQuery.data.items.map((project) => {
                  const coverUrl = safeExternalUrl(project.coverImageUrl);
                  const showCover =
                    Boolean(coverUrl) && !failedImages.has(coverUrl ?? "");
                  const trackCount = project.appliedToUs
                    ? project.mySponsorApplications.length
                    : 0;

                  return (
                    <Link
                      key={project.id}
                      href={`/sponsor/projects/${encodeURIComponent(project.id)}`}
                      className="glass-surface group flex flex-col overflow-hidden rounded-2xl transition-colors duration-150 hover:border-foreground/25 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                    >
                      <div className="aspect-video w-full overflow-hidden bg-input">
                        {showCover && coverUrl ? (
                          /* eslint-disable-next-line @next/next/no-img-element */
                          <img
                            src={coverUrl}
                            alt={project.name ?? "Project cover"}
                            referrerPolicy="no-referrer"
                            onError={() => markImageFailed(coverUrl)}
                            className="size-full object-cover"
                          />
                        ) : (
                          <div className="grid size-full place-items-center text-xs text-muted-foreground">
                            {project.teamName}
                          </div>
                        )}
                      </div>

                      <div className="flex flex-1 flex-col gap-3 p-5">
                        <div className="min-w-0 space-y-1">
                          <div className="flex items-start justify-between gap-2">
                            <h2 className="truncate text-base font-medium text-foreground transition-colors group-hover:text-primary">
                              {project.name?.trim() || "Untitled project"}
                            </h2>
                            {project.awards.length > 0 && (
                              <span className="inline-flex shrink-0 items-center gap-1 pt-0.5 font-mono text-xs text-primary tabular-nums">
                                <Trophy
                                  className="size-3.5"
                                  strokeWidth={1.5}
                                  aria-hidden="true"
                                />
                                {project.awards.length}
                              </span>
                            )}
                          </div>
                          <p className="truncate text-xs font-normal text-muted-foreground">
                            {project.teamName}
                            {project.mainTrack
                              ? ` · ${project.mainTrack.name}`
                              : ""}
                          </p>
                        </div>

                        {project.tagline && (
                          <p className="line-clamp-2 text-sm font-normal text-foreground/75">
                            {project.tagline}
                          </p>
                        )}

                        {trackCount > 0 && (
                          <p className="mt-auto pt-1 text-xs font-medium text-primary tabular-nums">
                            Applied to {trackCount}{" "}
                            {trackCount === 1 ? "track" : "tracks"}
                          </p>
                        )}
                      </div>
                    </Link>
                  );
                })}
              </div>
            )}

            <PaginationBar
              pagination={projectsQuery.data.pagination}
              onPageChange={setPage}
              disabled={projectsQuery.isFetching}
            />
          </>
        )}
      </main>
    </div>
  );
}

"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { notFound, usePathname, useRouter, useSearchParams } from "next/navigation";
import {
  ArrowRight,
  Download,
  Loader2,
  Search,
  Trophy,
  X,
} from "lucide-react";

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
  const [failedLogos, setFailedLogos] = useState<Set<string>>(() => new Set());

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
        index="02"
        title="Submitted projects"
        description="Browse all submitted projects and review applications to your tracks"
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

      <main className="w-full space-y-6 px-6 py-8 sm:px-8">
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
              placeholder="Search project or team"
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              className="pl-9"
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

          <Input
            value={chain}
            maxLength={60}
            aria-label="Filter by chain"
            placeholder="Chain (e.g. Base)"
            onChange={(e) => {
              setChain(e.target.value);
              setPage(1);
            }}
            className="w-40"
          />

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

        {hasInvalidUrlTrack && (
          <p role="alert" className="text-xs text-warning">
            The track in the URL does not belong to your organization and was ignored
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

        {projectsQuery.isPending && (
          <div className="space-y-3" aria-busy="true" aria-label="Loading projects">
            {[0, 1, 2, 3, 4].map((row) => (
              <Skeleton key={row} className="h-14 w-full rounded-sm bg-card" />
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

        {projectsQuery.data && (
          <>
            {projectsQuery.data.items.length === 0 ? (
              <div className="border-t border-border py-12 text-center text-sm text-muted-foreground">
                No submitted projects match these filters
              </div>
            ) : (
              <div className="overflow-x-auto border-t border-border">
                <table className="w-full text-left text-sm">
                  <thead>
                    <tr className="border-b border-border text-xs text-muted-foreground">
                      <th className="py-3 pr-4 font-medium">Project</th>
                      <th className="py-3 pr-4 font-medium">Team</th>
                      <th className="py-3 pr-4 font-medium">Main track</th>
                      <th className="py-3 pr-4 font-medium">Your track(s)</th>
                      <th className="py-3 pr-4 font-medium">Awards</th>
                      <th className="py-3 text-right font-medium">Action</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-border">
                    {projectsQuery.data.items.map((project) => {
                      const safeLogo = safeExternalUrl(project.logoUrl);
                      return (
                        <tr key={project.id}>
                          <td className="py-3 pr-4">
                            <div className="flex items-center gap-3">
                              {safeLogo && !failedLogos.has(safeLogo) && (
                                /* eslint-disable-next-line @next/next/no-img-element */
                                <img
                                  src={safeLogo}
                                  alt={project.name ?? "Project logo"}
                                  referrerPolicy="no-referrer"
                                  onError={() => markLogoFailed(safeLogo)}
                                  className="size-8 shrink-0 rounded-sm border border-border object-cover"
                                />
                              )}
                              <div className="min-w-0">
                                <p className="truncate font-medium text-foreground">
                                  {project.name?.trim() || "Untitled project"}
                                </p>
                                {project.tagline && (
                                  <p className="max-w-xs truncate text-xs text-muted-foreground">
                                    {project.tagline}
                                  </p>
                                )}
                              </div>
                            </div>
                          </td>
                          <td className="py-3 pr-4 text-xs text-foreground">
                            {project.teamName}
                          </td>
                          <td className="py-3 pr-4 text-xs text-muted-foreground">
                            {project.mainTrack?.name ?? "—"}
                          </td>
                          <td className="py-3 pr-4">
                            {project.appliedToUs &&
                            project.mySponsorApplications.length > 0 ? (
                              <div className="flex flex-col gap-1">
                                {project.mySponsorApplications.map((app) => (
                                  <div
                                    key={app.id}
                                    className="flex flex-wrap items-center gap-2 text-xs"
                                  >
                                    <span className="text-foreground">
                                      {app.trackName}
                                    </span>
                                    {app.feedbackRating !== null && (
                                      <span className="font-mono text-primary tabular-nums">
                                        {app.feedbackRating}/10
                                      </span>
                                    )}
                                  </div>
                                ))}
                              </div>
                            ) : (
                              <span className="text-xs text-muted-foreground">
                                —
                              </span>
                            )}
                          </td>
                          <td className="py-3 pr-4 font-mono text-xs text-foreground tabular-nums">
                            {project.awards.length > 0 ? (
                              <span className="inline-flex items-center gap-1 text-primary">
                                <Trophy
                                  className="size-3.5"
                                  strokeWidth={1.5}
                                  aria-hidden="true"
                                />
                                <span>{project.awards.length}</span>
                              </span>
                            ) : (
                              "—"
                            )}
                          </td>
                          <td className="py-3 text-right">
                            <Link
                              href={`/sponsor/projects/${encodeURIComponent(project.id)}`}
                              className="inline-flex items-center gap-1 text-xs font-medium text-foreground transition-colors hover:text-primary"
                            >
                              <span>Inspect</span>
                              <ArrowRight
                                className="size-3.5"
                                strokeWidth={1.5}
                                aria-hidden="true"
                              />
                            </Link>
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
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

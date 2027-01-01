"use client";

import { useState } from "react";
import Link from "next/link";
import { ArrowRight, Download, Loader2, Search, Trophy } from "lucide-react";

import { SELECT_CLASS } from "@/components/admin/form-styles";
import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { useExportAdminProjectsCsv } from "@/hooks/mutations/use-admin-export-mutations";
import { useAdminProjects } from "@/hooks/queries/use-admin-projects";
import { cn } from "@/lib/utils";
import type { ProjectStatus } from "@/types/api/projects";

export function AdminProjectsView({
  basePath = "/admin",
  index = "07",
}: {
  basePath?: "/admin" | "/oc";
  index?: string;
}) {
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState<ProjectStatus | "ALL">("ALL");
  const [awardsFilter, setAwardsFilter] = useState<"ALL" | "WITH" | "WITHOUT">(
    "ALL",
  );
  const [page, setPage] = useState(1);

  const projectsQuery = useAdminProjects({
    q: search,
    status: statusFilter === "ALL" ? undefined : statusFilter,
    hasAwards:
      awardsFilter === "ALL" ? undefined : awardsFilter === "WITH",
    page,
    limit: 25,
  });
  const exportProjects = useExportAdminProjectsCsv();

  return (
    <div>
      <PageHeader
        index={index}
        title="Projects"
        description={
          basePath === "/admin"
            ? "Inspect submissions, assign awards, and moderate project status"
            : "Inspect all team submissions and sponsor track feedback"
        }
        actions={
          <Button
            type="button"
            variant="outline"
            disabled={exportProjects.isPending}
            aria-busy={exportProjects.isPending}
            onClick={() => exportProjects.mutate()}
          >
            {exportProjects.isPending ? (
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
          <div className="relative w-full max-w-sm">
            <Search
              className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <Input
              value={search}
              placeholder="Search project or team"
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              className="pl-9"
            />
          </div>

          <select
            aria-label="Filter by status"
            value={statusFilter}
            onChange={(e) => {
              setStatusFilter(e.target.value as ProjectStatus | "ALL");
              setPage(1);
            }}
            className={SELECT_CLASS}
          >
            <option value="ALL">All statuses</option>
            <option value="SUBMITTED">Submitted</option>
            <option value="DRAFT">Draft</option>
            <option value="DISQUALIFIED">Disqualified</option>
          </select>

          <select
            aria-label="Filter by awards"
            value={awardsFilter}
            onChange={(e) => {
              setAwardsFilter(e.target.value as "ALL" | "WITH" | "WITHOUT");
              setPage(1);
            }}
            className={SELECT_CLASS}
          >
            <option value="ALL">All awards</option>
            <option value="WITH">With awards</option>
            <option value="WITHOUT">No awards</option>
          </select>
        </div>

        {exportProjects.error && (
          <p role="alert" className="text-sm text-destructive">
            {exportProjects.error.message}
          </p>
        )}

        {exportProjects.data?.truncated && (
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
                No projects match these filters
              </div>
            ) : (
              <div className="overflow-x-auto border-t border-border">
                <table className="w-full text-left text-sm">
                  <thead>
                    <tr className="border-b border-border text-xs text-muted-foreground">
                      <th className="py-3 pr-4 font-medium">Project</th>
                      <th className="py-3 pr-4 font-medium">Team</th>
                      <th className="py-3 pr-4 font-medium">Main track</th>
                      <th className="py-3 pr-4 font-medium">Status</th>
                      <th className="py-3 pr-4 font-medium">Awards</th>
                      <th className="py-3 text-right font-medium">Actions</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-border">
                    {projectsQuery.data.items.map((project) => (
                      <tr key={project.id}>
                        <td className="py-3 pr-4">
                          <p className="font-medium text-foreground">
                            {project.name?.trim() || "Untitled project"}
                          </p>
                          {project.tagline && (
                            <p className="max-w-xs truncate text-xs text-muted-foreground">
                              {project.tagline}
                            </p>
                          )}
                        </td>
                        <td className="py-3 pr-4 text-xs text-foreground">
                          {project.teamName}
                        </td>
                        <td className="py-3 pr-4 text-xs text-muted-foreground">
                          {project.mainTrack?.name ?? "—"}
                        </td>
                        <td className="py-3 pr-4">
                          <span
                            className={cn(
                              "font-mono text-xs",
                              project.status === "SUBMITTED"
                                ? "text-primary"
                                : project.status === "DISQUALIFIED"
                                  ? "text-destructive"
                                  : "text-muted-foreground",
                            )}
                          >
                            {project.status === "SUBMITTED"
                              ? "Submitted"
                              : project.status === "DISQUALIFIED"
                                ? "Disqualified"
                                : "Draft"}
                          </span>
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
                            href={`${basePath}/projects/${encodeURIComponent(project.id)}`}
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
                    ))}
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

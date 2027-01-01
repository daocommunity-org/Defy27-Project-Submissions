"use client";

import { useState } from "react";
import Link from "next/link";
import { ArrowRight, Download, Loader2, Search } from "lucide-react";

import { SELECT_CLASS } from "@/components/admin/form-styles";
import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { useExportAdminTeamsCsv } from "@/hooks/mutations/use-admin-export-mutations";
import { useAdminTeams } from "@/hooks/queries/use-admin-teams";
import { cn } from "@/lib/utils";

export function AdminTeamsView({
  basePath = "/admin",
  index = "06",
}: {
  basePath?: "/admin" | "/oc";
  index?: string;
}) {
  const [search, setSearch] = useState("");
  const [sizeFilter, setSizeFilter] = useState<"ALL" | "VALID" | "INVALID">(
    "ALL",
  );
  const [page, setPage] = useState(1);

  const teamsQuery = useAdminTeams({
    q: search,
    validSize:
      sizeFilter === "ALL" ? undefined : sizeFilter === "VALID",
    page,
    limit: 25,
  });
  const exportTeams = useExportAdminTeamsCsv();

  return (
    <div>
      <PageHeader
        index={index}
        title="Teams"
        description="Browse all teams, invite codes, and roster compliance"
        actions={
          <Button
            type="button"
            variant="outline"
            disabled={exportTeams.isPending}
            aria-busy={exportTeams.isPending}
            onClick={() => exportTeams.mutate()}
          >
            {exportTeams.isPending ? (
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
              placeholder="Search team, code, or member"
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              className="pl-9"
            />
          </div>

          <select
            aria-label="Filter by size validity"
            value={sizeFilter}
            onChange={(e) => {
              setSizeFilter(e.target.value as "ALL" | "VALID" | "INVALID");
              setPage(1);
            }}
            className={SELECT_CLASS}
          >
            <option value="ALL">All sizes</option>
            <option value="VALID">Valid size</option>
            <option value="INVALID">Needs members</option>
          </select>
        </div>

        {exportTeams.error && (
          <p role="alert" className="text-sm text-destructive">
            {exportTeams.error.message}
          </p>
        )}

        {exportTeams.data?.truncated && (
          <p className="text-xs text-warning">
            Export was truncated at the server row limit
          </p>
        )}

        {teamsQuery.isPending && (
          <div className="space-y-3" aria-busy="true" aria-label="Loading teams">
            {[0, 1, 2, 3, 4].map((row) => (
              <Skeleton key={row} className="h-14 w-full rounded-sm bg-card" />
            ))}
          </div>
        )}

        {!teamsQuery.isPending && teamsQuery.error && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {teamsQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={teamsQuery.isFetching}
              aria-busy={teamsQuery.isFetching}
              onClick={() => void teamsQuery.refetch()}
            >
              {teamsQuery.isFetching && (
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

        {teamsQuery.data && (
          <>
            {teamsQuery.data.items.length === 0 ? (
              <div className="border-t border-border py-12 text-center text-sm text-muted-foreground">
                No teams match these filters
              </div>
            ) : (
              <div className="overflow-x-auto border-t border-border">
                <table className="w-full text-left text-sm">
                  <thead>
                    <tr className="border-b border-border text-xs text-muted-foreground">
                      <th className="py-3 pr-4 font-medium">Team</th>
                      <th className="py-3 pr-4 font-medium">Invite code</th>
                      <th className="py-3 pr-4 font-medium">Members</th>
                      <th className="py-3 pr-4 font-medium">Status</th>
                      <th className="py-3 text-right font-medium">Actions</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-border">
                    {teamsQuery.data.items.map((team) => (
                      <tr key={team.id}>
                        <td className="py-3 pr-4 font-medium text-foreground">
                          {team.name}
                        </td>
                        <td className="py-3 pr-4 font-mono text-xs text-primary tabular-nums">
                          {team.joinCode}
                        </td>
                        <td className="py-3 pr-4 font-mono text-xs text-foreground tabular-nums">
                          {team.memberCount}/{team.maxTeamSize}
                        </td>
                        <td className="py-3 pr-4">
                          <span
                            className={cn(
                              "font-mono text-xs",
                              team.meetsMinSize ? "text-primary" : "text-warning",
                            )}
                          >
                            {team.meetsMinSize ? "Valid" : "Under min"}
                          </span>
                        </td>
                        <td className="py-3 text-right">
                          <Link
                            href={`${basePath}/teams/${encodeURIComponent(team.id)}`}
                            className="inline-flex items-center gap-1 text-xs font-medium text-foreground transition-colors hover:text-primary"
                          >
                            <span>View</span>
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
              pagination={teamsQuery.data.pagination}
              onPageChange={setPage}
              disabled={teamsQuery.isFetching}
            />
          </>
        )}
      </main>
    </div>
  );
}

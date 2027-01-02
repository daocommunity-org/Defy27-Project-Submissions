"use client";

import { useState } from "react";
import Link from "next/link";
import { Download, Loader2, Search } from "lucide-react";

import { PageHeader } from "@/components/layout/page-header";
import { PaginationBar } from "@/components/layout/pagination-bar";
import { Button, buttonVariants } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { SimpleSelect } from "@/components/ui/simple-select";
import { ListLoading } from "./list-loading";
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
    validSize: sizeFilter === "ALL" ? undefined : sizeFilter === "VALID",
    page,
    limit: 25,
  });
  const exportTeams = useExportAdminTeamsCsv();

  const hasFilters = search.length > 0 || sizeFilter !== "ALL";
  return (
    <div>
      <PageHeader
        index={index}
        title="Teams"
        description="Find a team, check its size, or view its members."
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

      <main className="space-y-6">
        <div className="staff-filters">
          <div className="relative w-full max-w-sm">
            <Search
              className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
              strokeWidth={1.5}
              aria-hidden="true"
            />
            <Input
              value={search}
              aria-label="Search team, code, or member"
              placeholder="Search team, code, or member"
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              className="pl-9"
            />
          </div>

          <SimpleSelect
            ariaLabel="Filter by size validity"
            value={sizeFilter}
            onValueChange={(value) => {
              setSizeFilter(value as "ALL" | "VALID" | "INVALID");
              setPage(1);
            }}
            options={[
              { value: "ALL", label: "All sizes" },
              { value: "VALID", label: "Valid size" },
              { value: "INVALID", label: "Needs members" },
            ]}
          />
          {hasFilters && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={() => {
                setSearch("");
                setSizeFilter("ALL");
                setPage(1);
              }}
            >
              Clear filters
            </Button>
          )}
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

        {(teamsQuery.isPending || teamsQuery.isPlaceholderData) && (
          <ListLoading label="Loading teams" />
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

        {teamsQuery.data && !teamsQuery.isPlaceholderData && (
          <>
            {teamsQuery.data.items.length === 0 ? (
              <div className="border-t border-border py-12 text-center text-sm text-muted-foreground">
                {hasFilters ? "No results match your filters" : "No teams yet"}
              </div>
            ) : (
              <div className="staff-results">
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
                        <td
                          data-label="Team"
                          className="py-3 pr-4 font-medium text-foreground"
                        >
                          {team.name}
                        </td>
                        <td
                          data-label="Invite code"
                          className="py-3 pr-4 font-mono text-xs text-primary tabular-nums"
                        >
                          {team.joinCode}
                        </td>
                        <td
                          data-label="Members"
                          className="py-3 pr-4 font-mono text-xs text-foreground tabular-nums"
                        >
                          {team.memberCount}/{team.maxTeamSize}
                        </td>
                        <td data-label="Status" className="py-3 pr-4">
                          <span
                            className={cn(
                              "text-sm font-medium",
                              team.meetsMinSize
                                ? "text-primary"
                                : "text-warning",
                            )}
                          >
                            {team.meetsMinSize ? "Ready" : "Below minimum"}
                          </span>
                        </td>
                        <td data-label="Actions" className="py-3 text-right">
                          <Link
                            href={`${basePath}/teams/${encodeURIComponent(team.id)}`}
                            className={buttonVariants({
                              variant: "outline",
                              size: "sm",
                            })}
                          >
                            <span>View</span>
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

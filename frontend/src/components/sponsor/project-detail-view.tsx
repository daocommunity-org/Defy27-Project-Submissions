"use client";

import { useEffect } from "react";
import Link from "next/link";
import { notFound, useRouter } from "next/navigation";
import { ChevronLeft, Loader2 } from "lucide-react";

import { ReviewLoading } from "./review-loading";
import { ProjectReview } from "./project-review";
import "./project-review.css";
import { Button } from "@/components/ui/button";
import { useSponsorProject } from "@/hooks/queries/use-sponsor-projects";
export function SponsorProjectDetailView({ projectId }: { projectId: string }) {
  const router = useRouter();
  const projectQuery = useSponsorProject(projectId);
  useEffect(() => {
    if (projectQuery.error?.status === 401) {
      router.replace("/login");
    }
  }, [projectQuery.error?.status, router]);

  if (
    projectQuery.error?.status === 404 ||
    projectQuery.error?.status === 403 ||
    projectQuery.error?.status === 400
  ) {
    notFound();
  }

  const project = projectQuery.data;
  return (
    <main className="project-review">
      <Link href="/sponsor/projects" className="review-back">
        <ChevronLeft className="size-4" strokeWidth={1.5} aria-hidden="true" />
        All projects
      </Link>
      {(projectQuery.isPending || projectQuery.error?.status === 401) && (
        <ReviewLoading />
      )}
      {!projectQuery.isPending &&
        projectQuery.error &&
        projectQuery.error.status !== 404 &&
        projectQuery.error.status !== 403 &&
        projectQuery.error.status !== 401 &&
        projectQuery.error.status !== 400 && (
          <div
            role="alert"
            className="flex flex-col gap-3 border-b border-destructive/60 pb-6 sm:flex-row sm:items-center sm:justify-between"
          >
            <p className="text-sm text-destructive">
              {projectQuery.error.message}
            </p>
            <Button
              variant="outline"
              disabled={projectQuery.isFetching}
              aria-busy={projectQuery.isFetching}
              onClick={() => void projectQuery.refetch()}
            >
              {projectQuery.isFetching && (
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

      {project && <ProjectReview key={project.id} project={project} />}
    </main>
  );
}

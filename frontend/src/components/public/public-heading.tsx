import type { ReactNode } from "react";
import { Skeleton } from "@/components/ui/skeleton";

interface PublicHeadingProps {
  title: string;
  description?: string;
  actions?: ReactNode;
  pending?: boolean;
}

export function PublicHeading({
  title,
  description,
  actions,
  pending,
}: PublicHeadingProps) {
  return (
    <div className="public-heading public-width pt-10 sm:pt-16">
      {actions && <div className="mb-6">{actions}</div>}
      {pending ? (
        <div
          aria-busy="true"
          aria-label="Loading details"
          className="space-y-4"
        >
          <Skeleton className="h-12 w-2/3 max-w-xl" />
          <Skeleton className="h-5 w-1/2 max-w-sm" />
        </div>
      ) : (
        <>
          <h1 className="max-w-[25ch] text-[clamp(2.3rem,5.3vw,5.5rem)] leading-[1.08] font-medium tracking-[-0.045em]">
            {title}
          </h1>
          {description && (
            <p className="mt-4 max-w-xl text-base leading-relaxed text-muted-foreground sm:text-lg">
              {description}
            </p>
          )}
        </>
      )}
    </div>
  );
}

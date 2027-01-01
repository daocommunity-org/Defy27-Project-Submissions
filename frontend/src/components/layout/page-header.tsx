import type { ReactNode } from "react";

interface PageHeaderProps {
  index?: string;
  title: string;
  description: string;
  actions?: ReactNode;
}

export function PageHeader({
  index,
  title,
  description,
  actions,
}: PageHeaderProps) {
  return (
    <div data-slot="page-header" className="border-b border-border">
      <div className="flex w-full flex-col gap-3 px-6 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-8">
        <div className="min-w-0 space-y-0.5">
          <div className="flex items-baseline gap-2.5">
            {index && (
              <span className="font-mono text-xs text-muted-foreground tabular-nums">
                [{index}]
              </span>
            )}
            <h1 className="text-xl font-medium tracking-tight text-foreground">
              {title}
            </h1>
          </div>
          <p className="text-xs text-muted-foreground">{description}</p>
        </div>
        {actions && (
          <div className="flex shrink-0 flex-wrap gap-2">{actions}</div>
        )}
      </div>
    </div>
  );
}

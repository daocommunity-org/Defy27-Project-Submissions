import Link from "next/link";
import { Loader2 } from "lucide-react";
import { Button, buttonVariants } from "@/components/ui/button";

export function WorkspaceError({
  message,
  isFetching,
  refetch,
}: {
  message: string;
  isFetching: boolean;
  refetch: () => void;
}) {
  return (
    <div className="defy-theme flex min-h-svh w-full items-center justify-center bg-background px-6 py-10 sm:px-8">
      <div
        role="alert"
        className="glass-surface max-w-lg space-y-4 rounded-2xl border-destructive/40 p-6"
      >
        <div className="space-y-1">
          <p className="text-sm font-medium text-destructive">
            Unable to load your workspace
          </p>
          <p className="text-sm text-muted-foreground">{message}</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            disabled={isFetching}
            aria-busy={isFetching}
            onClick={() => void refetch()}
          >
            {isFetching && (
              <Loader2
                className="size-4 animate-spin"
                strokeWidth={1.5}
                aria-hidden="true"
              />
            )}
            <span>Retry</span>
          </Button>
          <Link
            href="/login"
            className={buttonVariants({ variant: "ghost", size: "sm" })}
          >
            Back to sign in
          </Link>
        </div>
      </div>
    </div>
  );
}

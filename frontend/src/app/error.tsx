"use client";

import Link from "next/link";

import { Button, buttonVariants } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface ErrorPageProps {
  error: Error & { digest?: string };
  reset: () => void;
}

export default function ErrorPage({ reset }: ErrorPageProps) {
  return (
    <main className="bg-retro-grid flex min-h-screen flex-col justify-between bg-background px-6 py-10 text-foreground sm:px-12">
      <div className="flex items-center gap-2">
        <span className="size-2 bg-primary" aria-hidden="true" />
        <span className="text-base font-medium text-foreground">
          Defy &apos;27
        </span>
      </div>

      <div
        role="alert"
        className="mx-auto my-auto w-full max-w-md rounded-sm border border-destructive/60 bg-card p-8"
      >
        <p className="font-mono text-xs tabular-nums text-destructive">[500]</p>
        <h1 className="mt-3 text-2xl font-medium tracking-tight text-foreground">
          Something went wrong
        </h1>
        <p className="mt-2 text-sm text-muted-foreground">
          An unexpected error interrupted this page. Try again or return home.
        </p>

        <div className="mt-6 flex flex-wrap gap-3">
          <Button
            type="button"
            onClick={() => reset()}
            className="rounded-sm bg-primary text-primary-foreground shadow-[3px_3px_0_0_var(--accent)] transition-[background-color,transform] hover:bg-primary/90 active:translate-x-[1px] active:translate-y-[1px]"
          >
            Try again
          </Button>
          <Link
            href="/"
            className={cn(
              buttonVariants({ variant: "outline", size: "default" }),
              "rounded-sm border-border bg-background text-foreground hover:bg-muted",
            )}
          >
            Back to home
          </Link>
        </div>
      </div>

      <p className="font-mono text-xs text-muted-foreground">
        Defy &apos;27 Hackathon
      </p>
    </main>
  );
}

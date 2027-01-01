import Image from "next/image";
import Link from "next/link";

import { buttonVariants } from "@/components/ui/button";
import { cn } from "@/lib/utils";

export default function NotFoundPage() {
  return (
    <main className="flex min-h-screen flex-col justify-between bg-background px-6 py-10 text-foreground sm:px-12">
      <Link
        href="/"
        className="inline-flex w-fit items-center transition-opacity hover:opacity-85"
      >
        <Image
          src="/rectangle-logo.png"
          alt="Defy '27"
          width={112}
          height={24}
          className="h-6 w-auto object-contain"
        />
      </Link>

      <div className="mx-auto my-auto w-full max-w-md rounded-sm border border-border bg-card p-8">
        <p className="font-mono text-xs tabular-nums text-primary">[404]</p>
        <h1 className="mt-3 text-2xl font-medium tracking-tight text-foreground">
          Page not found
        </h1>
        <p className="mt-2 text-sm text-muted-foreground">
          The page you requested does not exist or may have moved
        </p>

        <div className="mt-6 flex flex-wrap gap-3">
          <Link
            href="/"
            className={cn(
              buttonVariants({ size: "default" }),
              "rounded-sm bg-primary text-primary-foreground shadow-[3px_3px_0_0_var(--accent)] transition-[background-color,transform] hover:bg-primary/90 active:translate-x-[1px] active:translate-y-[1px]",
            )}
          >
            Back to home
          </Link>
          <Link
            href="/login"
            className={cn(
              buttonVariants({ variant: "outline", size: "default" }),
              "rounded-sm border-border bg-background text-foreground hover:bg-muted",
            )}
          >
            Sign in
          </Link>
        </div>
      </div>

      <p className="font-mono text-xs text-muted-foreground">
        Defy &apos;27 Hackathon
      </p>
    </main>
  );
}

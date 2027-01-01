import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";

const SUBMISSION_STEPS = [
  {
    index: "01",
    title: "Form your team",
    description: "Create a team or join with an invite code",
  },
  {
    index: "02",
    title: "Document your build",
    description:
      "Add architecture, repository links, demo video, and sponsor tracks",
  },
  {
    index: "03",
    title: "Submit before deadline",
    description: "Finalize your entry for judging and the public showcase",
  },
] as const;

export default function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <div className="grid min-h-screen bg-background text-foreground lg:grid-cols-[1.15fr_0.85fr]">
      <aside className="hidden flex-col justify-between border-r border-border bg-background px-12 py-10 lg:flex">
        <Link
          href="/"
          className="inline-flex w-fit items-center gap-2.5 text-base font-medium text-foreground transition-colors hover:text-primary"
        >
          <Image
            src="/defy27-log.png"
            alt="Defy '27"
            width={28}
            height={28}
            priority
            className="size-7 object-contain"
          />
          <span>Defy &apos;27</span>
        </Link>

        <div className="max-w-lg py-8">
          <h1 className="text-4xl font-medium leading-tight tracking-tight text-foreground">
            Build, ship, and submit for Defy &apos;27
          </h1>
          <p className="mt-4 text-base leading-relaxed text-muted-foreground">
            Register your team, document your project, and publish your work to
            the hackathon showcase
          </p>

          <ol className="mt-8 border-t border-border">
            {SUBMISSION_STEPS.map((step) => (
              <li
                key={step.index}
                className="flex items-baseline gap-4 border-b border-border py-4"
              >
                <span className="shrink-0 font-mono text-xs tabular-nums text-primary">
                  [{step.index}]
                </span>
                <div className="space-y-1">
                  <p className="text-sm font-medium text-foreground">
                    {step.title}
                  </p>
                  <p className="text-sm text-muted-foreground">
                    {step.description}
                  </p>
                </div>
              </li>
            ))}
          </ol>
        </div>

        <p className="font-mono text-xs tabular-nums text-muted-foreground">
          Defy &apos;27 Hackathon
        </p>
      </aside>

      <main className="flex flex-col justify-between bg-background px-6 py-10 sm:px-12">
        <Link
          href="/"
          className="inline-flex w-fit items-center gap-2.5 text-base font-medium text-foreground transition-colors hover:text-primary lg:hidden"
        >
          <Image
            src="/defy27-log.png"
            alt="Defy '27"
            width={28}
            height={28}
            priority
            className="size-7 object-contain"
          />
          <span>Defy &apos;27</span>
        </Link>

        <div className="mx-auto my-auto w-full max-w-sm py-12 lg:py-0">
          {children}
        </div>

        <p className="text-center text-xs text-muted-foreground lg:text-left">
          Need access? Contact the Defy &apos;27 team
        </p>
      </main>
    </div>
  );
}

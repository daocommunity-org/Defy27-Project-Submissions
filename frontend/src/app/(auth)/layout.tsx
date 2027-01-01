import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { ArrowUpRight, FileText, Flag, Users, type LucideIcon } from "lucide-react";

interface SubmissionStep {
  index: string;
  icon: LucideIcon;
  title: string;
  description: string;
}

const SUBMISSION_STEPS: SubmissionStep[] = [
  {
    index: "01",
    icon: Users,
    title: "Form your team",
    description: "Create a team or join with an invite code",
  },
  {
    index: "02",
    icon: FileText,
    title: "Document your build",
    description:
      "Add architecture, repository links, demo video, and sponsor tracks",
  },
  {
    index: "03",
    icon: Flag,
    title: "Submit before deadline",
    description: "Finalize your entry for judging and the public showcase",
  },
];

export default function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <div className="relative flex min-h-screen flex-col justify-between overflow-hidden bg-background text-foreground">
      <Image
        src="/login-bg.png"
        alt=""
        fill
        preload
        sizes="100vw"
        className="pointer-events-none select-none object-cover object-center"
      />

      <header className="relative z-10 flex w-full items-center justify-between px-6 py-6 sm:px-12">
        <Link
          href="/"
          className="inline-flex w-fit items-center transition-opacity hover:opacity-85"
        >
          <Image
            src="/rectangle-logo.png"
            alt="Defy '27"
            width={130}
            height={28}
            preload
            className="h-7 w-auto object-contain"
          />
        </Link>

        <Link
          href="/showcase"
          className="inline-flex items-center gap-2 rounded-full border border-border bg-card px-3.5 py-1.5 text-xs font-medium text-foreground transition-colors hover:border-primary/50"
        >
          <span
            className="size-1.5 rounded-full bg-primary"
            aria-hidden="true"
          />
          <span>Hackathon</span>
        </Link>
      </header>

      <main className="relative z-10 mx-auto grid w-full max-w-6xl flex-1 items-center gap-12 px-6 py-6 sm:px-12 lg:grid-cols-[1.15fr_0.85fr] lg:gap-16">
        <section className="space-y-8">
          <div className="space-y-4">
            <h1 className="text-4xl font-medium leading-[1.08] tracking-tight text-foreground sm:text-5xl">
              Build, ship, and submit for
              <span className="mt-1 block text-primary">Defy &apos;27</span>
            </h1>
            <p className="max-w-lg text-base leading-relaxed text-muted-foreground">
              Register your team, document your project, and publish your work
              to the hackathon showcase
            </p>
          </div>

          <ol className="space-y-3">
            {SUBMISSION_STEPS.map((step) => {
              const Icon = step.icon;
              return (
                <li
                  key={step.index}
                  className="flex items-center gap-4 rounded-xl border border-border bg-card/90 px-4 py-3.5"
                >
                  <span className="flex size-9 shrink-0 items-center justify-center rounded-full border border-primary/25 bg-secondary font-mono text-xs font-medium text-primary tabular-nums">
                    {step.index}
                  </span>
                  <Icon
                    className="size-4 shrink-0 text-foreground/85"
                    strokeWidth={1.75}
                    aria-hidden="true"
                  />
                  <div className="min-w-0 space-y-0.5">
                    <p className="text-sm font-medium text-foreground">
                      {step.title}
                    </p>
                    <p className="text-xs text-muted-foreground">
                      {step.description}
                    </p>
                  </div>
                </li>
              );
            })}
          </ol>
        </section>

        <section className="mx-auto w-full max-w-md lg:ml-auto lg:mr-0">
          <div className="rounded-2xl border border-primary/25 bg-card/95 p-8 sm:p-10">
            {children}
          </div>
        </section>
      </main>

      <footer className="relative z-10 flex w-full flex-wrap items-center justify-between gap-4 border-t border-border/80 px-6 py-5 text-xs text-muted-foreground sm:px-12">
        <div className="flex flex-wrap items-center gap-4">
          <span className="font-mono tabular-nums">Defy &apos;27 Hackathon</span>
          <span className="h-3.5 w-px bg-border" aria-hidden="true" />
          <span>Dream. Build. Defy.</span>
        </div>
        <span className="inline-flex items-center gap-1.5">
          <span>Need access? Contact the Defy &apos;27 team</span>
          <ArrowUpRight
            className="size-3.5 text-primary"
            strokeWidth={1.75}
            aria-hidden="true"
          />
        </span>
      </footer>
    </div>
  );
}

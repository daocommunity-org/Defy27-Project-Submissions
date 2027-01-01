import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import {
  ArrowUpRight,
  Calendar,
  FileText,
  Flag,
  Users,
  Zap,
  type LucideIcon,
} from "lucide-react";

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

      <header className="relative z-10 flex w-full items-center justify-between px-6 py-6 sm:px-14">
        <Link
          href="/"
          className="inline-flex w-fit items-center transition-opacity hover:opacity-85"
        >
          <Image
            src="/rectangle-logo.png"
            alt="Defy '27"
            width={112}
            height={24}
            preload
            className="h-6 w-auto object-contain"
          />
        </Link>

        <Link
          href="/showcase"
          className="inline-flex items-center gap-2 rounded-full border border-border/80 bg-card/60 px-3.5 py-1.5 text-xs font-medium text-foreground backdrop-blur-sm transition-colors hover:border-primary/50"
        >
          <span
            className="size-1.5 rounded-full bg-primary"
            aria-hidden="true"
          />
          <span>Hackathon</span>
        </Link>
      </header>

      <main className="relative z-10 flex w-full flex-1 flex-col justify-center gap-12 px-6 py-6 sm:px-14 lg:flex-row lg:items-center lg:justify-between">
        <section className="w-full max-w-[440px] space-y-7">
          <div className="space-y-4">
            <h1 className="text-4xl font-semibold leading-[1.08] tracking-tight text-foreground sm:text-[42px]">
              Build, ship, and submit for
              <span className="mt-1 block text-primary">Defy &apos;27</span>
            </h1>
            <p className="max-w-[400px] text-sm leading-relaxed text-muted-foreground">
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
                  className="flex items-center gap-3.5 rounded-xl border border-border/70 bg-background/60 px-4 py-3.5 backdrop-blur-sm"
                >
                  <span className="flex size-8 shrink-0 items-center justify-center rounded-full border border-primary/25 bg-secondary/80 font-mono text-xs font-medium text-primary tabular-nums">
                    {step.index}
                  </span>
                  <Icon
                    className="size-4 shrink-0 text-foreground"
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

        <section className="w-full max-w-[400px] self-center lg:self-auto">
          <div className="rounded-2xl border border-primary/30 bg-card/70 p-8 shadow-[inset_0_1px_0_0_var(--border)] backdrop-blur-md sm:p-10">
            {children}
          </div>
        </section>
      </main>

      <footer className="relative z-10 flex w-full flex-wrap items-center justify-between gap-4 px-6 py-5 text-xs text-muted-foreground sm:px-14">
        <div className="flex flex-wrap items-center gap-4">
          <span className="inline-flex items-center gap-1.5 font-mono tabular-nums">
            <Calendar
              className="size-3.5 text-primary"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            <span>Defy &apos;27 Hackathon</span>
          </span>
          <span className="h-3.5 w-px bg-border" aria-hidden="true" />
          <span className="inline-flex items-center gap-1.5">
            <Zap
              className="size-3.5 text-primary"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            <span>Dream. Build. Defy.</span>
          </span>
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

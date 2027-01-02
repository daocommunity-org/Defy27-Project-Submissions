import { useState } from "react";
import { ArrowUpRight, Check, Copy, Loader2 } from "lucide-react";

import { SubmissionConfetti } from "@/components/projects/submission-confetti";
import { Button, buttonVariants } from "@/components/ui/button";
import {
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { submissionShare } from "@/lib/projects/submission-share";

export function SubmissionCelebration({
  name,
  share,
}: {
  name: string;
  share: ReturnType<typeof submissionShare>;
}) {
  const [copy, setCopy] = useState<"idle" | "pending" | "copied" | "manual">(
    "idle",
  );

  async function copyPost() {
    setCopy("pending");
    try {
      await navigator.clipboard.writeText(share.post);
      setCopy("copied");
    } catch {
      setCopy("manual");
    }
  }

  return (
    <>
      <SubmissionConfetti />
      <DialogHeader className="min-w-0">
        <div className="flex items-center gap-2 text-sm text-primary">
          <Check aria-hidden className="size-4" strokeWidth={1.5} />
          Defy ’27 · 100% complete
        </div>
        <DialogTitle
          aria-live="polite"
          className="text-xl font-medium sm:text-2xl"
        >
          Congratulations!
        </DialogTitle>
        <DialogDescription className="wrap-anywhere text-base">
          You submitted{" "}
          <strong className="font-medium text-foreground">{name}</strong> for
          judging.
        </DialogDescription>
      </DialogHeader>
      <div className="grid gap-3 border-t border-border pt-5 sm:grid-cols-2">
        {(
          [
            ["X", share.x],
            ["LinkedIn", share.linkedin],
          ] as const
        ).map(([network, href]) => (
          <a
            key={network}
            href={href}
            target="_blank"
            rel="noopener noreferrer"
            className={buttonVariants({
              variant: "outline",
              className: "rounded-sm",
            })}
          >
            Post on {network}
            <ArrowUpRight aria-hidden strokeWidth={1.5} />
          </a>
        ))}
      </div>
      <div className="space-y-2 text-xs text-muted-foreground">
        <p>
          To tag the organizer on LinkedIn, type @DAO Community and select its
          page.
        </p>
        <Button
          type="button"
          size="sm"
          variant="ghost"
          className="-ml-3 text-xs"
          onClick={copyPost}
          disabled={copy === "pending"}
          aria-busy={copy === "pending"}
        >
          {copy === "pending" ? (
            <Loader2 className="animate-spin" aria-hidden strokeWidth={1.5} />
          ) : (
            <Copy aria-hidden strokeWidth={1.5} />
          )}
          Copy LinkedIn post
        </Button>
        <span role="status">{copy === "copied" && "Copied"}</span>
        {copy === "manual" && (
          <textarea
            readOnly
            aria-label="LinkedIn post"
            className="w-full rounded-sm border border-border p-2"
            rows={5}
            onFocus={(event) => event.target.select()}
            value={share.post}
          />
        )}
      </div>
    </>
  );
}

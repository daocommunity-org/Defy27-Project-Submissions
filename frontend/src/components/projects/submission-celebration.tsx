import { useState } from "react";
import { Check, ChevronDown, Copy, Loader2 } from "lucide-react";

import { LinkedinIcon, XIcon } from "@/components/public/social-icons";
import { SubmissionConfetti } from "@/components/projects/submission-confetti";
import { Button } from "@/components/ui/button";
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
      <DialogHeader className="min-w-0 gap-2">
        <div
          className="mb-2 flex items-center gap-2 pr-6 text-sm text-primary"
          role="status"
        >
          <Check aria-hidden className="size-4" strokeWidth={1.5} />
          Congrats! Project submitted
        </div>
        <DialogTitle className="text-2xl leading-tight font-medium wrap-anywhere">
          {name}
        </DialogTitle>
        <DialogDescription className="text-sm leading-relaxed wrap-anywhere">
          {share.description}
        </DialogDescription>
      </DialogHeader>
      <div className="grid gap-3 min-[420px]:grid-cols-2">
        {(
          [
            ["X", share.x, XIcon],
            ["LinkedIn", share.linkedin, LinkedinIcon],
          ] as const
        ).map(([network, href, Icon]) => (
          <a
            key={network}
            href={href}
            target="_blank"
            rel="noopener noreferrer"
            className="inline-flex h-9 items-center justify-center gap-2 rounded-sm border border-foreground/20 bg-foreground/5 px-4 text-sm font-medium text-foreground transition-colors hover:bg-foreground/10 focus-visible:outline-2 focus-visible:outline-ring"
          >
            <Icon />
            Post on {network}
          </a>
        ))}
      </div>
      <details className="group min-w-0 border-t border-border pt-4 text-sm text-muted-foreground">
        <summary className="flex cursor-pointer list-none items-center justify-between text-xs hover:text-foreground focus-visible:outline-ring">
          Preview LinkedIn post
          <ChevronDown
            aria-hidden
            className="size-4 group-open:rotate-180"
            strokeWidth={1.5}
          />
        </summary>
        <p
          className="my-4 max-h-48 overflow-auto whitespace-pre-line wrap-anywhere text-foreground"
          tabIndex={0}
        >
          {share.post}
        </p>
        <p className="text-xs">
          To tag the organizer, type @DAO Community on LinkedIn and select its
          page.
        </p>
        <Button
          type="button"
          size="sm"
          variant="ghost"
          className="mt-2 -ml-3 text-xs"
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
      </details>
    </>
  );
}

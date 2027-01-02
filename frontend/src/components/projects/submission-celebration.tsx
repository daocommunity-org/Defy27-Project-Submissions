import { Check } from "lucide-react";

import { XIcon } from "@/components/public/social-icons";
import { SubmissionConfetti } from "@/components/projects/submission-confetti";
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
      <a
        href={share.x}
        target="_blank"
        rel="noopener noreferrer"
        className="inline-flex h-9 w-full items-center justify-center gap-2 rounded-sm border border-foreground/20 bg-foreground/5 px-4 text-sm font-medium text-foreground transition-colors hover:bg-foreground/10 focus-visible:outline-2 focus-visible:outline-ring"
      >
        <XIcon />
        Post on X
      </a>
    </>
  );
}

import { FileCode2 } from "lucide-react";

import { MarkdownProse } from "@/components/ui/markdown-prose";
import { safeExternalUrl } from "@/lib/url";
import type { SponsorProjectDetailDto } from "@/types/api/sponsor";

export function ReviewTracks({
  applications,
}: {
  applications: SponsorProjectDetailDto["mySponsorApplications"];
}) {
  if (applications.length === 0) return null;

  return (
    <div className="space-y-4">
      {applications.map((app) => (
        <article
          key={app.id}
          className="glass-surface space-y-4 rounded-2xl p-6"
        >
          <div className="flex flex-wrap items-center justify-between gap-3">
            <h3 className="text-base font-medium text-foreground">
              {app.trackName}
            </h3>
            {app.feedbackRating !== null && (
              <span className="font-mono text-sm font-medium text-primary tabular-nums">
                Team rating {app.feedbackRating}/10
              </span>
            )}
          </div>

          {app.integrationExplanation && (
            <div className="space-y-1">
              <h4 className="text-xs text-muted-foreground">
                Integration details
              </h4>
              <MarkdownProse content={app.integrationExplanation} />
            </div>
          )}

          {(() => {
            const refs = app.codeReferenceUrls.flatMap((url) => {
              const href = safeExternalUrl(url);
              if (!href) return [];
              const parsed = new URL(href);
              const file = parsed.pathname
                .split("/")
                .filter(Boolean)
                .slice(-2)
                .join("/");
              return [{ href, parsed, file }];
            });
            if (refs.length === 0) return null;
            return (
              <div className="space-y-1.5">
                <h4 className="text-xs text-muted-foreground">
                  Code references
                </h4>
                <ul className="space-y-1">
                  {refs.map(({ href, parsed, file }, i) => (
                    <li key={`${href}-${i}`}>
                      <a
                        className="inline-flex min-h-8 max-w-full items-center gap-2 text-sm text-foreground transition-colors hover:text-primary hover:underline"
                        href={href}
                        target="_blank"
                        rel="noopener noreferrer"
                      >
                        <FileCode2
                          className="size-4 shrink-0 text-muted-foreground"
                          strokeWidth={1.5}
                          aria-hidden="true"
                        />
                        <span className="truncate font-mono text-xs">
                          {file || parsed.hostname}
                          {parsed.hash}
                        </span>
                        {file && (
                          <span className="hidden text-xs text-muted-foreground sm:inline">
                            {parsed.hostname}
                          </span>
                        )}
                      </a>
                    </li>
                  ))}
                </ul>
              </div>
            );
          })()}

          {app.feedbackComment && (
            <div className="space-y-1">
              <h4 className="text-xs text-muted-foreground">
                Feedback from the team
              </h4>
              <MarkdownProse
                content={app.feedbackComment}
                className="text-muted-foreground"
              />
            </div>
          )}
        </article>
      ))}
    </div>
  );
}

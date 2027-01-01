"use client";

import ReactMarkdown from "react-markdown";
import { safeExternalUrl } from "@/lib/url";
import { cn } from "@/lib/utils";

interface MarkdownProseProps {
  content: string;
  className?: string;
}

/**
 * Renders untrusted user-authored Markdown safely (no raw HTML) using global
 * semantic theme tokens and Ubuntu / Ubuntu Mono typography.
 */
export function MarkdownProse({ content, className }: MarkdownProseProps) {
  return (
    <div
      className={cn(
        "w-full space-y-4 text-[0.9375rem] font-normal leading-7 text-foreground/85",
        className,
      )}
    >
      <ReactMarkdown
        allowedElements={[
          "p",
          "h2",
          "h3",
          "h4",
          "ul",
          "ol",
          "li",
          "strong",
          "em",
          "code",
          "pre",
          "blockquote",
          "a",
          "hr",
        ]}
        unwrapDisallowed
        components={{
          h2: ({ children }) => (
            <h3 className="pt-3 text-base font-medium tracking-[-0.01em] text-foreground">
              {children}
            </h3>
          ),
          h3: ({ children }) => (
            <h4 className="pt-2 text-sm font-medium text-foreground">
              {children}
            </h4>
          ),
          h4: ({ children }) => (
            <h5 className="pt-1 text-sm font-medium text-muted-foreground">
              {children}
            </h5>
          ),
          p: ({ children }) => <p className="leading-7">{children}</p>,
          ul: ({ children }) => (
            <ul className="list-disc space-y-1.5 pl-5 marker:text-muted-foreground">
              {children}
            </ul>
          ),
          ol: ({ children }) => (
            <ol className="list-decimal space-y-1.5 pl-5 marker:text-muted-foreground">
              {children}
            </ol>
          ),
          li: ({ children }) => <li className="pl-1 leading-7">{children}</li>,
          strong: ({ children }) => (
            <strong className="font-medium text-foreground">{children}</strong>
          ),
          em: ({ children }) => <em className="italic">{children}</em>,
          blockquote: ({ children }) => (
            <blockquote className="border-l-2 border-primary/50 pl-4 text-muted-foreground">
              {children}
            </blockquote>
          ),
          code: ({ children, className: codeClassName }) => {
            const isBlock = Boolean(codeClassName?.startsWith("language-"));
            if (isBlock) {
              return (
                <code className="block font-mono text-xs leading-6 text-foreground">
                  {children}
                </code>
              );
            }
            return (
              <code className="rounded-md bg-foreground/10 px-1.5 py-0.5 font-mono text-[0.8125rem] text-foreground">
                {children}
              </code>
            );
          },
          pre: ({ children }) => (
            <pre className="overflow-x-auto rounded-xl border border-border bg-card p-4">
              {children}
            </pre>
          ),
          a: ({ href, children }) => {
            const safe = safeExternalUrl(href);
            if (!safe) return <span>{children}</span>;
            return (
              <a
                href={safe}
                target="_blank"
                rel="noopener noreferrer"
                className="text-primary underline-offset-4 hover:underline"
              >
                {children}
              </a>
            );
          },
          hr: () => <hr className="border-border" />,
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
}

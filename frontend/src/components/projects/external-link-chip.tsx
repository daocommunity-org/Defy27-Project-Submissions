import { ExternalLink } from "lucide-react";

import { safeExternalUrl } from "@/lib/url";

export function ExternalLinkChip({
  href,
  label,
}: {
  href: string | null | undefined;
  label: string;
}) {
  const safe = safeExternalUrl(href);
  if (!safe) return null;
  return (
    <a
      href={safe}
      target="_blank"
      rel="noopener noreferrer"
      className="inline-flex h-8 items-center gap-1.5 rounded-sm border border-border bg-card px-3 text-xs text-foreground transition-colors hover:border-primary/60 hover:text-primary"
    >
      <span>{label}</span>
      <ExternalLink className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
    </a>
  );
}

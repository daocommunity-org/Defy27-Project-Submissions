import { Globe } from "lucide-react";
import { safeExternalUrl } from "@/lib/url";

export function SponsorWebsite({ website }: { website: string | null }) {
  const url = safeExternalUrl(website);
  if (!url) return null;
  return (
    <a
      href={url}
      target="_blank"
      rel="noopener noreferrer"
      className="inline-flex min-h-9 min-w-0 items-center gap-2 text-sm text-foreground/80 hover:text-primary"
    >
      <Globe aria-hidden className="size-4 shrink-0" strokeWidth={1.5} />
      {new URL(url).hostname.replace(/^www\./, "")}
    </a>
  );
}

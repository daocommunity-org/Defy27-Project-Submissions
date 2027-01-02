import { useState } from "react";
import { getInitials, safeExternalUrl } from "@/lib/url";

const sizes = {
  regular: "size-12 sm:size-14",
  profile: "size-16 sm:size-24",
  byline: "size-5",
};

export function SponsorMark({
  sponsor,
  size = "regular",
}: {
  sponsor: { name: string; logoUrl: string | null };
  size?: keyof typeof sizes;
}) {
  const [failed, setFailed] = useState<string | null>(null);
  const url = safeExternalUrl(sponsor.logoUrl);
  if (!url || url === failed) {
    if (size === "byline") return null;
    return (
      <span
        aria-hidden
        className={`grid shrink-0 place-items-center rounded-full bg-primary/10 font-medium text-primary ${size === "profile" ? "text-2xl sm:text-3xl" : "text-base"} ${sizes[size]}`}
      >
        {getInitials(sponsor.name)}
      </span>
    );
  }
  return (
    // eslint-disable-next-line @next/next/no-img-element
    <img
      alt=""
      src={url}
      referrerPolicy="no-referrer"
      loading={size === "regular" ? "lazy" : "eager"}
      className={`shrink-0 object-contain ${sizes[size]}`}
      onError={() => setFailed(url)}
    />
  );
}

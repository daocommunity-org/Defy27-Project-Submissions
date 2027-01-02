import { useState } from "react";
import type { ProjectAwardDto } from "@/types/api/admin";
import type { TrackDto } from "@/types/api/tracks";
import { getInitials, safeExternalUrl } from "@/lib/url";

type AwardProps = {
  award: ProjectAwardDto;
  tracks?: TrackDto[];
  small?: boolean;
};

export function AwardMark({ award, tracks, small = false }: AwardProps) {
  const sponsor = tracks?.find((track) => track.id === award.trackId)?.sponsor;
  const name = sponsor?.name || award.sponsorName || award.trackName;
  const logo = safeExternalUrl(sponsor?.logoUrl);
  const [failedLogo, setFailedLogo] = useState<string | null>(null);
  return (
    <span
      title={name}
      aria-hidden="true"
      className={`grid shrink-0 place-items-center overflow-hidden rounded-full bg-card font-medium text-primary ring-2 ring-background outline -outline-offset-1 outline-foreground/15 ${small ? "size-6 text-[10px]" : "size-10 text-sm"}`}
    >
      {logo && logo !== failedLogo ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          alt=""
          src={logo}
          referrerPolicy="no-referrer"
          loading="lazy"
          onError={() => setFailedLogo(logo)}
          className="size-full object-contain"
        />
      ) : (
        getInitials(name)
      )}
    </span>
  );
}

export function AwardStack({
  awards,
  tracks,
}: {
  awards: ProjectAwardDto[];
  tracks?: TrackDto[];
}) {
  if (!awards.length) return null;
  return (
    <span
      className="inline-flex shrink-0 items-center gap-2.5"
      title={awards.map((award) => award.trackName).join(", ")}
    >
      <span className="flex -space-x-2">
        {awards.slice(0, 3).map((award) => (
          <AwardMark key={award.awardId} award={award} tracks={tracks} small />
        ))}
        {awards.length > 3 && (
          <span
            className="grid size-6 place-items-center rounded-full bg-card text-[10px] ring-2 ring-background"
            aria-hidden
          >
            +{awards.length - 3}
          </span>
        )}
      </span>
      <span className="inline-flex items-center gap-1 text-sm text-primary tabular-nums">
        {awards.length}
        <span className="sr-only">
          {" "}
          {awards.length === 1 ? "award" : "awards"}
        </span>
      </span>
    </span>
  );
}

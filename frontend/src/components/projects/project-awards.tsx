"use client";
import Link from "next/link";
import { AwardMark } from "@/components/public/award-mark";
import { useTracks } from "@/hooks/queries/use-tracks";
import type { ProjectAwardDto } from "@/types/api/admin";

export function ProjectAwards({ awards }: { awards: ProjectAwardDto[] }) {
  const sponsorTracks = useTracks(
    "SPONSOR",
    awards.some((award) => award.trackKind === "SPONSOR"),
  );
  if (!awards.length) return null;
  return (
    <section>
      <h2>Awards</h2>
      <ul className="space-y-6">
        {awards.map((award) => (
          <li key={award.awardId}>
            <Link
              href={`/tracks/${encodeURIComponent(award.trackId)}`}
              className="group flex items-start gap-3"
            >
              <AwardMark award={award} tracks={sponsorTracks.data?.items} />
              <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
                  <span>{award.prizeName}</span>
                  <span className="text-primary tabular-nums">
                    {award.prize}
                  </span>
                </div>
                <span className="mt-1 block text-sm leading-relaxed font-normal text-muted-foreground group-hover:text-foreground">
                  {award.trackName}
                </span>
              </div>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
}

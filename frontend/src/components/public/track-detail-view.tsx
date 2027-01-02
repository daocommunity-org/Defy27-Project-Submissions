"use client";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Check, ExternalLink, Trophy } from "lucide-react";
import { MarkdownProse } from "@/components/ui/markdown-prose";
import { useTrack } from "@/hooks/queries/use-tracks";
import { useEvent } from "@/hooks/queries/use-event";
import { safeExternalUrl } from "@/lib/url";
import { DirectoryError } from "./directory-controls";
import { DirectoryDetail } from "./directory-detail";
import { SponsorWebsite } from "./sponsor-website";
import { SponsorMark } from "./sponsor-mark";
import { PrizeList } from "./prize-list";
import styles from "./directory.module.css";

export function PublicTrackDetailView({ trackId }: { trackId: string }) {
  const query = useTrack(trackId);
  const event = useEvent();
  if (
    !query.isFetching &&
    (query.error?.status === 404 || query.error?.status === 400)
  )
    notFound();
  const track = query.data;
  const sponsor = track?.sponsor;

  const resources =
    track?.resources.flatMap((resource) => {
      const url = safeExternalUrl(resource.url);
      return url ? [{ url, label: resource.label }] : [];
    }) ?? [];
  const hasBrief = Boolean(
    track?.description?.trim() ||
    track?.qualificationRequirements.length ||
    track?.extraPoints.length ||
    resources.length,
  );
  return (
    <DirectoryDetail section="tracks" pending={query.isPending}>
      {query.error ? (
        <DirectoryError
          busy={query.isFetching}
          retry={() => void query.refetch()}
        />
      ) : (
        track && (
          <>
            <header>
              <h1>{track.name}</h1>
              <div className={styles.contacts}>
                {sponsor ? (
                  <>
                    <Link
                      className="inline-flex min-h-9 min-w-0 items-center gap-2 text-sm hover:text-primary"
                      href={`/sponsors/${encodeURIComponent(sponsor.id)}`}
                    >
                      <SponsorMark sponsor={sponsor} size="byline" />
                      <span>
                        <span className="font-normal text-muted-foreground">
                          By{" "}
                        </span>
                        {sponsor.name}
                      </span>
                    </Link>
                    <SponsorWebsite website={sponsor.websiteUrl} />
                  </>
                ) : (
                  <span className="text-sm text-muted-foreground">
                    {track.kind === "MAIN" ? "Main track" : "Sponsor track"}
                  </span>
                )}
                {event.data?.showcaseOpen && (
                  <Link
                    className="inline-flex min-h-10 items-center text-sm text-primary hover:underline underline-offset-4 sm:ml-auto"
                    href={`/showcase?${track.kind === "MAIN" ? "mainTrackId" : "sponsorTrackId"}=${encodeURIComponent(track.id)}`}
                  >
                    View projects
                  </Link>
                )}
              </div>
            </header>
            <div className={`${styles.detail} ${styles.brief}`}>
              {hasBrief && (
                <div className={styles.guidelines}>
                  {track.description?.trim() && (
                    <MarkdownProse
                      className={styles.prose}
                      content={track.description}
                    />
                  )}
                  {[
                    {
                      title: "Requirements",
                      items: track.qualificationRequirements,
                    },
                    { title: "Extra points", items: track.extraPoints },
                  ].map(
                    ({ title, items }) =>
                      items.length > 0 && (
                        <section key={title}>
                          <h2 className="mb-5">{title}</h2>
                          <ul className="space-y-3.5">
                            {items.map((item, i) => (
                              <li
                                key={i}
                                className="flex max-w-[72ch] gap-3 leading-7 font-normal text-foreground/85"
                              >
                                {title === "Requirements" ? (
                                  <Check
                                    className="mt-1.5 size-4 shrink-0 text-primary"
                                    aria-hidden
                                  />
                                ) : (
                                  <span
                                    className="mt-3 ml-1 size-1.5 shrink-0 rounded-full bg-primary"
                                    aria-hidden
                                  />
                                )}
                                <span>{item}</span>
                              </li>
                            ))}
                          </ul>
                        </section>
                      ),
                  )}
                  {resources.length > 0 && (
                    <section>
                      <h2 className="mb-3">Resources</h2>
                      <ul className="divide-y divide-foreground/10">
                        {resources.map(({ url, label }, i) => (
                          <li key={i}>
                            <a
                              className="flex items-center justify-between gap-4 py-4 hover:text-primary"
                              href={url}
                              target="_blank"
                              rel="noopener noreferrer"
                            >
                              <span>
                                {label}
                                <span className="mt-1 block text-sm font-normal text-muted-foreground">
                                  {new URL(url).hostname}
                                </span>
                              </span>
                              <ExternalLink
                                className="size-4 shrink-0 text-muted-foreground"
                                aria-hidden
                              />
                            </a>
                          </li>
                        ))}
                      </ul>
                    </section>
                  )}
                </div>
              )}
              {track.prizes.length > 0 && (
                <aside
                  aria-labelledby="track-prizes"
                  className={`glass-surface ${styles.prizePanel}`}
                >
                  <h2 id="track-prizes" className="flex items-center gap-3">
                    <Trophy
                      aria-hidden
                      className="size-5 text-primary"
                      strokeWidth={1.5}
                    />
                    Prizes
                  </h2>
                  <PrizeList prizes={track.prizes} />
                </aside>
              )}
              {!hasBrief && !track.prizes.length && (
                <p className="text-muted-foreground">
                  Track details haven’t been announced yet.
                </p>
              )}
            </div>
          </>
        )
      )}
    </DirectoryDetail>
  );
}

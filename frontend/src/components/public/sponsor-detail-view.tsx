"use client";
import Link from "next/link";
import { notFound } from "next/navigation";

import { MarkdownProse } from "@/components/ui/markdown-prose";
import { useEvent } from "@/hooks/queries/use-event";
import { usePublicSponsor } from "@/hooks/queries/use-public-sponsors";
import { safeExternalUrl } from "@/lib/url";
import { stripMarkdown } from "@/lib/markdown";

import { SponsorMark } from "./sponsor-mark";
import {
  SponsorSocialLinks,
  hasValidSocialLinks,
} from "./sponsor-social-links";
import { DirectoryError } from "./directory-controls";
import { DirectoryDetail } from "./directory-detail";
import { SponsorWebsite } from "./sponsor-website";
import { PrizeList } from "./prize-list";
import styles from "./directory.module.css";

export function PublicSponsorDetailView({ sponsorId }: { sponsorId: string }) {
  const query = usePublicSponsor(sponsorId);
  const event = useEvent();
  if (
    !query.isFetching &&
    (query.error?.status === 404 || query.error?.status === 400)
  )
    notFound();
  const sponsor = query.data;
  const hasAbout = Boolean(sponsor?.description?.trim());
  const hasTracks = Boolean(sponsor?.tracks.length);
  const hasPrizes = sponsor?.tracks.some((track) => track.prizes.length > 0);

  return (
    <DirectoryDetail section="sponsors" pending={query.isPending}>
      {query.error ? (
        <DirectoryError
          busy={query.isFetching}
          retry={() => void query.refetch()}
        />
      ) : (
        sponsor && (
          <>
            <header className={styles.identity}>
              <SponsorMark sponsor={sponsor} size="profile" />
              <h1>{sponsor.name}</h1>
              {(safeExternalUrl(sponsor.websiteUrl) ||
                hasValidSocialLinks(sponsor)) && (
                <nav
                  className={styles.profileLinks}
                  aria-label={`${sponsor.name} links`}
                >
                  <SponsorWebsite website={sponsor.websiteUrl} />
                  <SponsorSocialLinks
                    urls={sponsor}
                    variant="icons"
                    className={styles.socials}
                  />
                </nav>
              )}
            </header>
            {(hasAbout || hasTracks) && (
              <div className={styles.detail}>
                {hasAbout && sponsor.description && (
                  <section className="min-w-0">
                    <h2 className="mb-5">About</h2>
                    <MarkdownProse
                      content={sponsor.description}
                      className={styles.prose}
                    />
                  </section>
                )}
                {hasTracks && (
                  <section
                    aria-labelledby="sponsor-tracks"
                    className={`glass-surface ${styles.prizePanel}`}
                  >
                    <h2 id="sponsor-tracks">
                      {hasPrizes ? "Tracks & prizes" : "Tracks"}
                    </h2>
                    <div className="divide-y divide-foreground/10">
                      {sponsor.tracks.map((track) => (
                        <article
                          key={track.id}
                          className="space-y-5 py-6 last:pb-0"
                        >
                          <h3>
                            <Link
                              href={`/tracks/${encodeURIComponent(track.id)}`}
                              className="hover:text-primary"
                            >
                              {track.name}
                            </Link>
                          </h3>
                          {track.description?.trim() && (
                            <p className={styles.summary}>
                              {stripMarkdown(track.description)}
                            </p>
                          )}
                          {track.prizes.length > 0 && (
                            <PrizeList prizes={track.prizes} compact />
                          )}
                          <div className="flex flex-wrap items-center gap-4">
                            <Link
                              className="public-action action-lime min-w-32 flex-1"
                              href={`/tracks/${encodeURIComponent(track.id)}`}
                              aria-label={`View ${track.name} track`}
                            >
                              View track
                            </Link>
                            {event.data?.showcaseOpen && (
                              <Link
                                className="text-sm hover:text-primary"
                                href={`/showcase?sponsorTrackId=${encodeURIComponent(track.id)}`}
                              >
                                View projects
                              </Link>
                            )}
                          </div>
                        </article>
                      ))}
                    </div>
                  </section>
                )}
              </div>
            )}
          </>
        )
      )}
    </DirectoryDetail>
  );
}
